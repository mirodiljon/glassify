use crate::{glass::*, model::*, ui::*};
use std::{
    mem::{size_of, zeroed},
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    System::{LibraryLoader::GetModuleHandleW, Threading::*},
    UI::{HiDpi::*, Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*},
};
mod player;
mod system;
mod window;
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}
fn decode(s: &[u16]) -> String {
    String::from_utf16_lossy(&s[..s.iter().position(|&c| c == 0).unwrap_or(s.len())])
}
use std::{
    sync::mpsc::{channel, Receiver, Sender},
    time::Instant,
};
use window::*;
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
use windows_sys::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent};
use windows_sys::Win32::{
    Media::{timeBeginPeriod, timeEndPeriod},
    System::{DataExchange::*, Memory::*},
};
const WM_MOUSELEAVE: u32 = 0x2a3;
const HOST: &str = "Glassify.Desktop.Controller.v2";
const VIEW: &str = "Glassify.Desktop.Layer.v2";
enum Job {
    Icons(Vec<(String, Vec<u32>)>),
    Items(Vec<Item>),
    Light(usize, Option<u32>),
    Weather(usize, Option<(i32, i32)>),
    Paper(usize, Option<image::RgbImage>),
}
struct Desktop {
    host: HWND,
    tray: NOTIFYICONDATAW,
    traymsg: u32,
    layers: Vec<Layer>,
    m: Model,
    art: Art,
    player: player::Player,
    tx: Sender<Job>,
    rx: Receiver<Job>,
    prev: (u64, u64),
    desk: RECT,
    scale: f32,
    loading_icons: bool,
    pressed: Option<(usize, Hit)>,
    focus: bool,
    stop: bool,
    ms: u64,
    weather_at: u64,
    light_request: usize,
    paper_request: usize,
    surrogate: Option<u16>,
    // Hotkeys that another program already holds: Space, D, F.
    busy: [bool; 3],
    // False until the tray icon is added; retried while Explorer starts up.
    tray_ok: bool,
}
fn copy_text(dest: &mut [u16], v: &str) {
    dest.fill(0);
    let n = dest.len() - 1;
    for (p, c) in dest[..n].iter_mut().zip(v.encode_utf16()) {
        *p = c
    }
}
const QUIT_ASK: &str = "Glassify butunlay yopilsinmi?\nPanellar va vidjetlar ekrandan yo‘qoladi. Faqat panelni yopish uchun Esc tugmasini yoki panel tashqarisini bosing.";
unsafe fn message(owner: HWND, s: &str, ask: bool) -> bool {
    let kind = if ask {
        MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2
    } else {
        MB_OK | MB_ICONINFORMATION
    };
    MessageBoxW(owner, wide(s).as_ptr(), wide("Glassify").as_ptr(), kind) == IDYES
}
fn persist(a: Act) -> bool {
    matches!(
        a,
        Act::Toggle(_)
            | Act::Theme(_)
            | Act::Mode(_)
            | Act::Blur(_)
            | Act::Speed(_)
            | Act::Glass
            | Act::FocusLen(_)
            | Act::Size(_)
            | Act::Pin(_)
            | Act::Add
            | Act::Task(_)
            | Act::Remove(_)
            | Act::City(_)
    )
}
impl Desktop {
    fn send<F: FnOnce() -> Job + Send + 'static>(&self, job: F) {
        let tx = self.tx.clone();
        let hw = self.host as usize;
        std::thread::spawn(move || unsafe {
            let co = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
            let result = job();
            if co {
                CoUninitialize()
            }
            if tx.send(result).is_ok() {
                PostMessageW(hw as HWND, RESULT, 0, 0);
            }
        });
    }
    fn want_icons(&mut self) {
        if self.loading_icons {
            return;
        }
        let mut keys = vec![];
        let mut ids = self.m.pins();
        if self.m.page == Page::Apps {
            ids.extend(self.m.matches().into_iter().skip(self.m.scroll).take(24));
        }
        for i in ids {
            let key = &self.m.apps[i].key;
            if i >= BUILT.len() && !self.art.images.contains_key(key) && !keys.contains(key) {
                keys.push(key.clone());
            }
        }
        if !keys.is_empty() {
            self.loading_icons = true;
            self.send(move || Job::Icons(unsafe { extract(keys) }));
        }
    }
    fn start_scan(&mut self) {
        if self.m.scanning {
            return;
        }
        self.m.scanning = true;
        self.send(|| Job::Items(unsafe { system::scan() }))
    }
    fn forecast(&mut self) {
        self.weather_at = u64::MAX;
        if let Some(i) = self.m.p.city {
            self.m.fetching = true;
            self.send(move || Job::Weather(i, unsafe { system::forecast(i) }))
        }
    }
    fn light(&mut self, val: Option<u32>) {
        self.light_request += 1;
        let i = self.light_request;
        self.send(move || Job::Light(i, unsafe { system::light(val) }))
    }
    fn paper(&mut self) {
        self.paper_request += 1;
        let i = self.paper_request;
        if self.m.p.system_bg {
            self.send(move || Job::Paper(i, unsafe { system::wallpaper() }))
        }
    }
    fn receive(&mut self) {
        while let Ok(j) = self.rx.try_recv() {
            match j {
                Job::Icons(images) => {
                    self.loading_icons = false;
                    if self.art.images.len() > 300 {
                        self.art.images.clear()
                    }
                    self.art.images.extend(images);
                    self.layers[DOCK].dirty = true;
                    if self.m.page == Page::Apps {
                        self.layers[POP].dirty = true;
                    }
                }
                Job::Items(items) => {
                    self.m.apps.truncate(BUILT.len());
                    self.m.apps.extend(items);
                    self.m.scanning = false;
                    self.m.selection = 0;
                    if self.m.page == Page::Apps {
                        self.m.scroll = 0;
                        self.layers[POP].dirty = true;
                    }
                    self.layers[DOCK].dirty = true;
                }
                Job::Light(i, v) if self.light_request == i => {
                    self.m.stats.light = v;
                    if self.m.page == Page::Center {
                        self.layers[POP].dirty = true;
                    }
                }
                Job::Weather(i, v) if self.m.p.city == Some(i) => {
                    self.m.weather = v;
                    self.m.fetching = false;
                    self.weather_at = self.ms + if v.is_some() { 1800000 } else { 300000 };
                    if self.m.page == Page::Home {
                        self.layers[POP].dirty = true
                    }
                }
                Job::Paper(i, v) if self.paper_request == i => {
                    self.art.paper = v;
                    self.art.epoch += 1;
                    self.refresh(false)
                }
                _ => {}
            }
        }
    }
    fn refresh(&mut self, raise: bool) {
        for l in &mut self.layers {
            l.dirty = true;
            l.raise |= raise;
        }
    }
    fn raise_widgets(&mut self) {
        for (i, l) in self.layers.iter_mut().enumerate() {
            if i != POP && l.shown {
                l.raise = true;
                l.dirty = true;
            }
        }
    }
    fn pop(&self) -> HWND {
        self.layers[POP].h
    }
    fn save(&mut self) {
        if self.m.p.save(&system::storage()).is_err() {
            self.m.tell("Sozlamalar saqlanmadi", self.ms);
            self.layers[POP].dirty = true;
        }
    }
    unsafe fn open(&mut self, pg: Page) {
        let was = self.m.page;
        self.m.open(pg);
        self.surrogate = None;
        self.layers[POP].mo = Motion::default();
        self.layers[POP].anim = false;
        if pg == Page::Center {
            self.light(None)
        }
        if matches!(pg, Page::Home | Page::Center) {
            self.set_audio(None, false);
        }
        if was != pg && pg != Page::Closed && self.m.p.motion() > 0 {
            self.layers[POP].opening = Some(self.ms)
        }
        self.focus = pg != Page::Closed;
        self.refresh(self.focus);
        if pg == Page::Closed {
            self.layers[POP].shown = false;
            ShowWindow(self.pop(), SW_HIDE);
        }
    }
    unsafe fn set_audio(&mut self, v: Option<u32>, toggle: bool) {
        if let Some((level, mute)) = system::audio(v, toggle) {
            self.m.stats.volume = Some(level);
            self.m.stats.mute = mute
        } else {
            self.m.stats.volume = None;
            if toggle || v.is_some() {
                system::link("sound");
            }
        }
        self.layers[RIGHT].dirty = true;
    }
    unsafe fn tick(&mut self) {
        if !self.tray_ok && self.ms / 1000 % 5 == 0 {
            self.tray_ok = Shell_NotifyIconW(NIM_ADD, &self.tray) != 0;
        }
        let was = self.m.now;
        self.m.now = system::time();
        if was.min != self.m.now.min || was.h != self.m.now.h {
            self.layers[RIGHT].dirty = true;
            if self.m.page == Page::Calendar {
                self.layers[POP].dirty = true
            }
        }
        let play = self.m.audio.playing;
        self.player.tick(&mut self.m.audio);
        let running = self.m.deadline.is_some();
        if self.m.tick(self.ms) {
            let mut tr = self.tray;
            tr.uFlags = NIF_INFO;
            tr.dwInfoFlags = NIIF_INFO;
            copy_text(&mut tr.szInfoTitle, "Glassify");
            copy_text(&mut tr.szInfo, "Taymer vaqti tugadi.");
            Shell_NotifyIconW(NIM_MODIFY, &tr);
        }
        if play || running || self.m.p.mode == 2 {
            self.layers[ISLAND].dirty = true;
        }
        if self.m.page == Page::Home || self.m.p.mode == 2 || self.m.p.widget {
            system::sample(&mut self.prev, &mut self.m.stats);
            if self.m.p.widget && self.m.page == Page::Closed {
                self.layers[SIDE].dirty = true;
            }
        }
        if matches!(self.m.page, Page::Home | Page::Center) && self.pressed.is_none() {
            self.set_audio(None, false)
        }
        if self.m.page == Page::Home
            || self.m.page == Page::Center
            || running && self.m.page == Page::Focus
            || play && self.m.page == Page::Music
        {
            self.layers[POP].dirty = true
        }
        if !self.m.note.is_empty() && self.ms >= self.m.until {
            self.m.note.clear();
            self.layers[POP].dirty = true
        }
        if self.ms >= self.weather_at {
            self.forecast()
        }
    }
    unsafe fn menu(&mut self) {
        let menu = CreatePopupMenu();
        // A shortcut that failed to register is not advertised.
        let key =
            |name: &'static str, long: &'static str, busy: bool| if busy { name } else { long };
        for (i, name) in [
            key(
                "Asosiy panel",
                "Asosiy panel   ·   Ctrl+Alt+D",
                self.busy[1],
            ),
            key("Ilovalar", "Ilovalar   ·   Ctrl+Alt+Space", self.busy[0]),
            key("Fokus", "Fokus   ·   Ctrl+Alt+F", self.busy[2]),
            "Boshqaruv",
            "Sozlamalar",
            "Mavzular",
            "Glassifydan chiqish",
        ]
        .iter()
        .enumerate()
        {
            if i == 6 {
                AppendMenuW(menu, MF_SEPARATOR, 0, null());
            }
            AppendMenuW(menu, MF_STRING, i + 1, wide(name).as_ptr());
        }
        let mut pos = zeroed();
        GetCursorPos(&mut pos);
        SetForegroundWindow(self.host);
        let answer = TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_RIGHTBUTTON,
            pos.x,
            pos.y,
            0,
            self.host,
            null(),
        );
        DestroyMenu(menu);
        PostMessageW(self.host, WM_NULL, 0, 0);
        let fg = GetForegroundWindow();
        let ours = fg == self.host || fg == self.pop();
        if answer == 0 && self.m.page != Page::Closed && ours {
            // The menu took focus from the open panel. Give it back, so the
            // deactivation queued meanwhile does not close the panel.
            self.focus = true;
        } else if answer == 7 {
            if message(null_mut(), QUIT_ASK, true) {
                self.stop = true
            }
        } else if (1..=6).contains(&answer) {
            self.open(
                [
                    Page::Home,
                    Page::Apps,
                    Page::Focus,
                    Page::Center,
                    Page::Settings,
                    Page::Themes,
                ][answer as usize - 1],
            )
        }
    }
    unsafe fn action(&mut self, a: Act, val: i32) {
        use Act::*;
        let pop = self.pop();
        match a {
            Idle => return,
            Go(pg) => {
                self.open(if self.m.page == pg { Page::Closed } else { pg });
                return;
            }
            Input => {
                SetForegroundWindow(pop);
                SetFocus(pop);
                return;
            }
            Quit => {
                if message(pop, QUIT_ASK, true) {
                    self.stop = true;
                }
                return;
            }
            Run(i) => {
                let Some(item) = self.m.apps.get(i) else {
                    return;
                };
                let key = item.key.clone();
                self.open(Page::Closed);
                if !system::run_item(&key) {
                    message(null_mut(), "Ilova ochilmadi. Yorliqni tekshiring.", false);
                }
                return;
            }
            Link(k) => {
                self.open(Page::Closed);
                if !system::link(k) {
                    message(
                        null_mut(),
                        "Bo‘lim ochilmadi. Fonlar papkasi va Windows sozlamalarini tekshiring.",
                        false,
                    );
                }
                return;
            }
            SearchFiles => {
                let q = self.m.query.clone();
                self.open(Page::Closed);
                if !system::search(&q) {
                    message(null_mut(), "Fayl qidiruvi ochilmadi.", false);
                }
                return;
            }
            Power(i) => {
                let q = [
                    "Kompyuter qulflansinmi?",
                    "Windows hisobidan chiqilsinmi?\nAvval ochiq fayllarni saqlang.",
                    "Uyqu rejimiga o‘tilsinmi?",
                    "Kompyuter qayta yuklansinmi?\nAvval ochiq fayllarni saqlang.",
                    "Kompyuter o‘chirilsinmi?\nAvval ochiq fayllarni saqlang.",
                ][i];
                if message(pop, q, true) {
                    self.open(Page::Closed);
                    if !system::power(i) {
                        message(null_mut(), "Windows amalni bajara olmadi.", false);
                    }
                }
                return;
            }
            Remove(i) => {
                if !message(pop, "Vazifa ro‘yxatdan olib tashlansinmi?", true) {
                    return;
                }
                self.m.change(Remove(i), self.ms)
            }
            Media(i) => {
                let ok = if i == 2 {
                    self.player.load(pop, &mut self.m.audio)
                } else {
                    self.player.command(i, &mut self.m.audio)
                };
                if !ok {
                    self.m.tell("Fayl yoki pleyerni tekshiring", self.ms);
                }
                self.layers[ISLAND].dirty = true
            }
            Seek => self.player.seek(&mut self.m.audio, val),
            Mute => self.set_audio(None, true),
            Volume => self.set_audio(Some(val as u32), false),
            Light => {
                self.m.stats.light = Some(val.max(1) as u32);
                self.light(Some(val as u32));
            }
            Glass => {
                self.m.p.glass = val;
                self.refresh(false)
            }
            Scan => self.start_scan(),
            Toggle(i) => {
                if i == 0 && !system::set_startup(!self.m.p.startup) {
                    message(pop,"Avtomatik ishga tushish sozlanmadi. Papka yo‘lini va Windows ruxsatlarini tekshiring.",false);
                    return;
                }
                self.m.change(a, self.ms);
                if i == 5 {
                    self.paper()
                }
                let l = &mut self.layers[POP];
                l.mo.toggle = Some(i);
                l.mo.phase = 0.;
                l.anim = true;
                l.last = self.ms;
                self.refresh(i == 1);
            }
            Mode(i) => {
                self.m.p.mode = i;
                self.open(if i == 1 { Page::Focus } else { Page::Closed });
            }
            City(i) => {
                self.m.p.city = i;
                self.m.weather = None;
                self.m.fetching = false;
                self.forecast();
                self.open(Page::Home);
            }
            _ => {
                self.m.change(a, self.ms);
                if matches!(a, Theme(_) | Size(_) | Pin(_) | Blur(_) | Speed(_)) {
                    self.scale = scale(self.desk, &self.m.p);
                    self.refresh(false)
                }
                if matches!(a, Clock(_) | Start | Reset | FocusLen(_)) {
                    self.layers[ISLAND].dirty = true;
                }
            }
        }
        if persist(a) {
            self.save()
        }
        self.layers[POP].dirty = true;
    }
    unsafe fn key(&mut self, key: u16) {
        match key {
            VK_ESCAPE => self.open(Page::Closed),
            VK_RETURN => match self.m.page {
                Page::Apps => {
                    if let Some(i) = self.m.matches().get(self.m.selection) {
                        self.action(Act::Run(*i), 0)
                    } else if !self.m.query.trim().is_empty() && calc(&self.m.query).is_none() {
                        self.action(Act::SearchFiles, 0)
                    }
                }
                Page::Focus => self.action(Act::Add, 0),
                _ => {}
            },
            VK_LEFT | VK_RIGHT | VK_UP | VK_DOWN | VK_NEXT | VK_PRIOR => {
                let n = if matches!(key, VK_NEXT | VK_PRIOR) {
                    if self.m.page == Page::Apps {
                        24
                    } else {
                        5
                    }
                } else if matches!(key, VK_UP | VK_DOWN) && self.m.page == Page::Apps {
                    6
                } else {
                    1
                };
                self.action(
                    Act::Scroll(if matches!(key, VK_LEFT | VK_UP | VK_PRIOR) {
                        -n
                    } else {
                        n
                    }),
                    0,
                )
            }
            86 if GetKeyState(VK_CONTROL as i32) < 0
                && matches!(self.m.page, Page::Focus | Page::Apps) =>
            {
                if OpenClipboard(self.pop()) != 0 {
                    let h = GetClipboardData(13);
                    if !h.is_null() {
                        let p = GlobalLock(h);
                        if !p.is_null() {
                            let txt = decode(std::slice::from_raw_parts(
                                p.cast(),
                                (GlobalSize(h) / 2).min(512),
                            ));
                            self.m.input(&txt);
                            GlobalUnlock(h);
                        }
                    }
                    CloseClipboard();
                    self.layers[POP].dirty = true;
                }
            }
            _ => {}
        }
    }
    unsafe fn event(&mut self, (hw, msg, wp, lp): Event) {
        if msg == self.traymsg && hw == self.host {
            self.tray_ok = Shell_NotifyIconW(NIM_ADD, &self.tray) != 0;
            // Explorer restarted: put the widgets back in front of the new desktop.
            self.raise_widgets();
            return;
        }
        match msg {
            FOREGROUND => {
                // Win+D and clicks on the wallpaper bring the desktop to the front,
                // which would cover the bars and the widget. Show them on top of it.
                if is_desktop(wp as HWND) {
                    self.raise_widgets();
                }
                return;
            }
            TRAY => {
                match lp as u32 {
                    WM_RBUTTONUP => self.menu(),
                    WM_LBUTTONUP => self.open(Page::Home),
                    NIN_BALLOONUSERCLICK => self.open(Page::Focus),
                    _ => {}
                }
                return;
            }
            WAKE => {
                self.open(Page::Home);
                return;
            }
            WM_HOTKEY => {
                let p = match wp {
                    1 => Page::Apps,
                    2 => Page::Home,
                    _ => Page::Focus,
                };
                self.action(Act::Go(p), 0);
                return;
            }
            WM_DISPLAYCHANGE | WM_SETTINGCHANGE if hw == self.host => {
                self.desk = work();
                self.scale = scale(self.desk, &self.m.p);
                if msg == WM_DISPLAYCHANGE || wp as u32 == SPI_SETDESKWALLPAPER {
                    self.paper()
                }
                self.refresh(false);
                return;
            }
            WM_CLOSE if hw == self.host => {
                // Alt+F4 on the hidden controller must not end Glassify. Only
                // "Glassifydan chiqish" in the menu or in Settings does that.
                if self.m.page != Page::Closed {
                    self.open(Page::Closed);
                }
                return;
            }
            _ => {}
        }
        let Some(id) = self.layers.iter().position(|l| l.h == hw) else {
            return;
        };
        let sc = self.scale;
        let unscale = |coord: i16| (coord as f32 / sc).floor() as i32 - PAD;
        let x = unscale(lp as i16);
        let y = unscale((lp >> 16) as i16);
        let hit = self.layers[id].hit(x, y);
        match msg {
            WM_ACTIVATE
                if id == POP
                    && wp as u16 == 0
                    && GetForegroundWindow() != hw
                    && !self.focus
                    && self.m.page != Page::Closed =>
            {
                self.open(Page::Closed)
            }
            WM_CLOSE => self.open(Page::Closed),
            WM_KEYDOWN if id == POP => self.key(wp as u16),
            WM_CHAR if id == POP && matches!(self.m.page, Page::Focus | Page::Apps) => {
                let ch = wp as u16;
                if (0xd800..=0xdbff).contains(&ch) {
                    self.surrogate = Some(ch);
                    return;
                }
                if ch == 8 || ch >= 32 {
                    let v = if let Some(s) = self.surrogate.take() {
                        String::from_utf16_lossy(&[s, ch])
                    } else {
                        String::from_utf16_lossy(&[ch])
                    };
                    self.m.input(&v);
                    self.layers[POP].dirty = true;
                }
            }
            WM_MOUSEMOVE => {
                let mut t = TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hw,
                    dwHoverTime: 0,
                };
                TrackMouseEvent(&mut t);
                let cursor = LoadCursorW(
                    null_mut(),
                    match hit.a {
                        Act::Idle => IDC_ARROW,
                        Act::Input => IDC_IBEAM,
                        _ => IDC_HAND,
                    },
                );
                CURSOR.store(cursor, std::sync::atomic::Ordering::Relaxed);
                SetCursor(cursor);
                if let Some((who, h)) = self.pressed {
                    if id == who {
                        let val = h.value(x);
                        match h.a {
                            Act::Volume => self.m.stats.volume = Some(val as u32),
                            Act::Light => self.m.stats.light = Some(val as u32),
                            Act::Glass => self.m.p.glass = val,
                            _ => return,
                        }
                        self.layers[id].dirty = true;
                    }
                    return;
                }
                self.layers[id].hover(hit.a, self.ms);
            }
            WM_MOUSELEAVE => {
                CURSOR.store(null_mut(), std::sync::atomic::Ordering::Relaxed);
                self.layers[id].hover(Act::Idle, self.ms)
            }
            WM_LBUTTONDOWN => {
                SetCapture(hw);
                self.pressed = Some((id, hit));
                self.layers[id].mo.pressed = hit.a;
                self.layers[id].dirty = true;
            }
            WM_LBUTTONUP => {
                let down = self.pressed.take();
                ReleaseCapture();
                self.layers[id].mo.pressed = Act::Idle;
                self.layers[id].dirty = true;
                if let Some((who, h)) = down {
                    if who == id
                        && (hit.a == h.a
                            || matches!(h.a, Act::Glass | Act::Volume | Act::Light | Act::Seek))
                    {
                        self.action(h.a, h.value(x));
                    }
                }
            }
            WM_CAPTURECHANGED => {
                if let Some((who, _)) = self.pressed.take() {
                    self.layers[who].mo.pressed = Act::Idle;
                    self.layers[who].dirty = true;
                }
            }
            WM_RBUTTONUP => {
                if let Act::Run(i) = hit.a {
                    if id == DOCK || id == POP && self.m.page == Page::Apps {
                        self.action(Act::Pin(i), 0);
                        return;
                    }
                }
                self.menu()
            }
            WM_MOUSEWHEEL if id == POP => {
                let d = if ((wp >> 16) as i16) < 0 { 1 } else { -1 };
                self.action(
                    Act::Scroll(if self.m.page == Page::Apps { 24 * d } else { d }),
                    0,
                )
            }
            _ => {}
        }
    }
    unsafe fn drive(&mut self) {
        let now = Instant::now();
        let mut tick = 1000u64;
        let mut precision = false;
        let mut frame_at = 0;
        loop {
            let mut msg = zeroed::<MSG>();
            while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                if msg.message == WM_QUIT {
                    self.stop = true;
                    break;
                }
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            self.ms = now.elapsed().as_millis() as u64;
            for e in events() {
                self.event(e);
                if self.stop {
                    break;
                }
            }
            if self.stop {
                break;
            }
            self.receive();
            if self.ms >= tick {
                self.tick();
                tick = self.ms + 1000 - self.ms % 1000;
            }
            if self.ms >= frame_at || self.focus {
                if self.layers[DOCK].dirty || self.m.page == Page::Apps && self.layers[POP].dirty {
                    self.want_icons();
                }
                for (i, l) in self.layers.iter_mut().enumerate() {
                    if l.dirty || l.anim || l.opening.is_some() {
                        l.present(i, &self.m, self.desk, self.scale, &mut self.art, self.ms);
                    }
                }
                if self.focus {
                    SetForegroundWindow(self.pop());
                    SetFocus(self.pop());
                    self.focus = false;
                }
                frame_at = self.ms + 12;
            }
            let active = self
                .layers
                .iter()
                .any(|l| l.anim || l.opening.is_some() || l.dirty);
            if active != precision {
                if active {
                    timeBeginPeriod(1);
                } else {
                    timeEndPeriod(1);
                }
                precision = active;
            }
            let wake = if active { frame_at.min(tick) } else { tick };
            let delay = wake.saturating_sub(now.elapsed().as_millis() as u64) as u32;
            MsgWaitForMultipleObjectsEx(0, null(), delay, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
        }
        if precision {
            timeEndPeriod(1);
        }
    }
}
pub fn run() {
    unsafe {
        let restart = std::env::args_os().any(|a| a == "--restart");
        // A restart after a crash starts quietly, like a start at sign-in.
        let login = restart || std::env::args_os().any(|a| a == "--login");
        system::keep_alive(restart);
        let name = wide("Local\\Glassify.Desktop.v2");
        let mut one = CreateMutexW(null(), 0, name.as_ptr());
        if restart {
            // Wait until the crashed copy has fully closed.
            for _ in 0..40 {
                if one.is_null() || GetLastError() != ERROR_ALREADY_EXISTS {
                    break;
                }
                CloseHandle(one);
                Sleep(250);
                one = CreateMutexW(null(), 0, name.as_ptr());
            }
        }
        if !one.is_null() && GetLastError() == ERROR_ALREADY_EXISTS {
            if !login {
                let other = FindWindowW(wide(HOST).as_ptr(), null());
                if !other.is_null() {
                    let mut pid = 0;
                    GetWindowThreadProcessId(other, &mut pid);
                    AllowSetForegroundWindow(pid);
                    PostMessageW(other, WAKE, 0, 0);
                }
            }
            CloseHandle(one);
            return;
        }
        let com = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
        let inst = GetModuleHandleW(null());
        let icon = LoadIconW(inst, 1usize as *const u16);
        if !register(HOST, inst, icon) || !register(VIEW, inst, icon) {
            message(null_mut(), "Glassify oynasi yaratilmadi.", false);
            return;
        }
        let host = create(HOST, inst, true, false);
        system::HOST_WINDOW.store(host, std::sync::atomic::Ordering::Relaxed);
        let layers: Vec<_> = (0..6)
            .map(|i| Layer::new(create(VIEW, inst, false, i == POP)))
            .collect();
        if host.is_null() || layers.iter().any(|l| l.h.is_null()) {
            message(null_mut(), "Windows panelni ocha olmadi.", false);
            return;
        }
        let mut tray = zeroed::<NOTIFYICONDATAW>();
        tray.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        tray.hWnd = host;
        tray.uID = 1;
        tray.uCallbackMessage = TRAY;
        tray.uFlags = NIF_MESSAGE | NIF_TIP | NIF_ICON;
        tray.hIcon = icon;
        copy_text(&mut tray.szTip, "Glassify  ·  Ctrl + Alt + D");
        let tray_ok = Shell_NotifyIconW(NIM_ADD, &tray) != 0;
        let (mut prefs, first) = Prefs::load(&system::storage());
        let current = system::startup_state();
        let target = login_value(&system::app_path().to_string_lossy());
        let mut fail = false;
        // Only the first interactive run enables sign-in by default. Never re-add
        // a removed entry during a subsequent logon.
        if first && !login {
            prefs.startup = system::set_startup(true);
            fail = !prefs.startup;
        } else if prefs.startup && current.is_some() && current != target && !login {
            prefs.startup = system::set_startup(true);
            fail = !prefs.startup;
        } else {
            prefs.startup = current.is_some() && current == target;
        }
        let mut m = Model::new(prefs);
        m.now = system::time();
        m.user = std::env::var("USERNAME").unwrap_or_else(|_| "Foydalanuvchi".into());
        let desk = work();
        let scale = scale(desk, &m.p);
        let (tx, rx) = channel();
        let mut d = Desktop {
            host,
            tray,
            traymsg: RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()),
            layers,
            m,
            art: Art::new(),
            player: player::Player::default(),
            tx,
            rx,
            prev: (0, 0),
            desk,
            scale,
            loading_icons: false,
            pressed: None,
            focus: false,
            stop: false,
            ms: 0,
            weather_at: u64::MAX,
            light_request: 0,
            paper_request: 0,
            surrogate: None,
            busy: [false; 3],
            tray_ok,
        };
        for (i, k) in [VK_SPACE, 68, 70].iter().enumerate() {
            d.busy[i] = RegisterHotKey(
                host,
                (i + 1) as i32,
                MOD_CONTROL | MOD_ALT | MOD_NOREPEAT,
                *k as u32,
            ) == 0;
        }
        if d.busy[1] {
            copy_text(&mut d.tray.szTip, "Glassify");
            Shell_NotifyIconW(NIM_MODIFY, &d.tray);
        }
        d.start_scan();
        d.paper();
        d.forecast();
        system::sample(&mut d.prev, &mut d.m.stats);
        if !login {
            d.open(Page::Home);
        }
        let taken: Vec<&str> = ["Space", "D", "F"]
            .iter()
            .zip(d.busy)
            .filter(|(_, b)| *b)
            .map(|(k, _)| *k)
            .collect();
        if !taken.is_empty() {
            let text = format!(
                "Ctrl + Alt + {} boshqa dastur band qilgan. Panellarni soat yonidagi belgidan oching.",
                taken.join(", ")
            );
            if login {
                // No panel opens at sign-in, so say it in a Windows notification.
                let mut tr = d.tray;
                tr.uFlags = NIF_INFO;
                tr.dwInfoFlags = NIIF_WARNING;
                copy_text(&mut tr.szInfoTitle, "Glassify");
                copy_text(&mut tr.szInfo, &text);
                Shell_NotifyIconW(NIM_MODIFY, &tr);
            } else {
                d.m.tell(
                    &format!("Ctrl + Alt + {} boshqa dasturda band", taken.join(", ")),
                    0,
                );
            }
        } else if fail {
            d.m.tell("Avtomatik ishga tushish sozlanmadi", 0);
        }
        if !login && system::from_temp() {
            // Run from inside the ZIP: Windows deletes that copy later, and the
            // sign-in entry then points at nothing.
            message(
                null_mut(),
                "Glassify ZIP arxiv ichidan ochildi. Windows bu nusxani keyinroq o‘chiradi, shunda kompyuter yoqilganda Glassify ishga tushmaydi.\n\nArxivni o‘ng tugma bilan bosib “Extract All” (Hammasini chiqarish) ni tanlang va Glassify.exe ni chiqarilgan papkadan oching.",
                false,
            );
        }
        d.save();
        let hook = SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            null_mut(),
            Some(foreground),
            0,
            0,
            WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
        );
        d.drive();
        if !hook.is_null() {
            UnhookWinEvent(hook);
        }
        Shell_NotifyIconW(NIM_DELETE, &d.tray);
        for i in 1..=3 {
            UnregisterHotKey(host, i);
        }
        for l in &d.layers {
            DestroyWindow(l.h);
        }
        DestroyWindow(host);
        drop(d);
        if com {
            CoUninitialize()
        }
        if !one.is_null() {
            CloseHandle(one);
        }
    }
}
