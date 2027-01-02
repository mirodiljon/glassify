use serde::{Deserialize, Serialize};
use std::{fs, path::Path};
pub const THEMES: [(&str, u32); 7] = [
    ("Okean", 0x99efff),
    ("Yalpiz", 0x8effca),
    ("Lavanda", 0xe3b6ff),
    ("O‘rik", 0xffc09c),
    ("Muz", 0xa6daff),
    ("Atirgul", 0xffb1d7),
    ("Grafit", 0xd8dff7),
];
pub const CITIES: [(&str, &str); 14] = [
    ("Andijon", "40.78,72.34"),
    ("Toshkent", "41.30,69.28"),
    ("Farg‘ona", "40.39,71.79"),
    ("Namangan", "41.00,71.67"),
    ("Samarqand", "39.65,66.97"),
    ("Buxoro", "39.77,64.42"),
    ("Qarshi", "38.86,65.79"),
    ("Termiz", "37.22,67.28"),
    ("Jizzax", "40.12,67.84"),
    ("Guliston", "40.49,68.78"),
    ("Navoiy", "40.10,65.38"),
    ("Urganch", "41.55,60.63"),
    ("Nukus", "42.46,59.61"),
    ("Qo‘qon", "40.53,70.94"),
];
pub const MODES: [(&str, &str); 4] = [
    ("Standart", "panels-top-left"),
    ("Fokus", "timer"),
    ("O‘yin", "gamepad-2"),
    ("Sokin", "moon"),
];
pub const PERIOD: [&str; 3] = ["Fokus", "Tanaffus", "Dam olish"];
pub const MONTH: [&str; 12] = [
    "yanvar", "fevral", "mart", "aprel", "may", "iyun", "iyul", "avgust", "sentabr", "oktabr",
    "noyabr", "dekabr",
];
pub const WEEK: [&str; 7] = [
    "Yakshanba",
    "Dushanba",
    "Seshanba",
    "Chorshanba",
    "Payshanba",
    "Juma",
    "Shanba",
];
pub const BUILT: [(&str, &str, &str, u32); 12] = [
    ("@files", "Fayllar", "folder", 0xffd06c),
    ("@web", "Brauzer", "globe", 0x75e6fa),
    ("@notes", "Bloknot", "notebook-pen", 0x87bcff),
    ("@calc", "Kalkulyator", "calculator", 0xc7b4ff),
    ("@settings", "Windows sozlamalari", "settings", 0xc6daeb),
    ("@snip", "Skrinshot", "scissors", 0xffb4bb),
    ("@paint", "Paint", "palette", 0xf4afd8),
    ("@terminal", "Terminal", "terminal", 0xadecd7),
    ("@taskmgr", "Jarayonlar", "activity", 0x9cdeb6),
    ("@docs", "Hujjatlar", "files", 0xffd585),
    ("@downs", "Yuklamalar", "folder-open", 0x93e8ff),
    ("@control", "Boshqaruv", "panels-top-left", 0xbebbfa),
];

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Prefs {
    pub theme: usize,
    pub mode: usize,
    pub city: Option<usize>,
    pub widget: bool,
    pub top: bool,
    pub glass: i32,
    pub blur: usize,
    pub speed: usize,
    pub size: usize,
    pub dock: bool,
    pub island: bool,
    pub system_bg: bool,
    pub focus: u32,
    pub startup: bool,
    pub pins: Vec<String>,
    pub tasks: Vec<(String, bool)>,
    // Settings format. Files written before 2.1 have no value here and read as 0.
    #[serde(default)]
    pub ver: u32,
}
// 2.1 shows the side widget on the desktop by default.
pub const PREFS_VER: u32 = 2;
impl Default for Prefs {
    fn default() -> Self {
        Self {
            theme: 0,
            mode: 0,
            city: None,
            widget: true,
            top: false,
            glass: 67,
            blur: 1,
            speed: 1,
            size: 1,
            dock: true,
            island: true,
            system_bg: true,
            focus: 25,
            startup: true,
            pins: BUILT[..4].iter().map(|v| v.0.into()).collect(),
            tasks: vec![],
            ver: PREFS_VER,
        }
    }
}
impl Prefs {
    pub fn tidy(&mut self) {
        self.theme = self.theme.min(6);
        self.mode = self.mode.min(3);
        self.city = self.city.filter(|i| *i < CITIES.len());
        self.glass = self.glass.clamp(0, 100);
        self.blur = self.blur.min(2);
        self.speed = self.speed.min(3);
        self.size = self.size.min(2);
        self.focus = self.focus.clamp(5, 90);
        self.pins.truncate(8);
        self.tasks.truncate(500);
    }
    pub fn motion(&self) -> u64 {
        [0, 155, 240, 360][self.speed]
    }
    pub fn migrate(data: &str) -> Self {
        let mut p = Self::default();
        let mut it = data.lines();
        let Some(header) = it.next() else { return p };
        let a = header.split_whitespace().collect::<Vec<_>>();
        if a.len() != 6 || a[0] != "OQIM1" {
            return p;
        }
        p.theme = [1, 0, 2, 3, 4, 5, 6][a[1].parse::<usize>().unwrap_or(1).min(6)];
        p.mode = a[2].parse().unwrap_or(0);
        p.city = a[3].parse().ok();
        p.widget = a[4] == "1";
        p.top = a[5] == "1";
        p.pins.clear();
        for s in it {
            if let Some(k) = s.strip_prefix('P') {
                p.pins.push(k.into())
            } else if let Some(t) = s.strip_prefix(['Y', 'N']) {
                p.tasks.push((t.into(), s.starts_with('Y')))
            }
        }
        p.tidy();
        p
    }
    fn read(path: &Path) -> Option<Self> {
        let s = fs::read(path).ok()?;
        let mut p = serde_json::from_slice::<Self>(&s).ok()?;
        if p.ver < PREFS_VER {
            // Older versions hid the widget unless it was switched on.
            p.widget = true;
            p.ver = PREFS_VER;
        }
        p.tidy();
        Some(p)
    }
    pub fn load(path: &Path) -> (Self, bool) {
        if let Some(p) = Self::read(path) {
            return (p, false);
        }
        // A damaged prefs.json is moved aside, never overwritten, and the last
        // good copy is used instead, so tasks and pins survive a power cut.
        let existed = path.exists();
        if existed {
            let _ = fs::rename(path, path.with_extension("broken.json"));
        }
        let backup = path.with_extension("bak");
        if let Some(p) = Self::read(&backup) {
            return (p, false);
        }
        let old = path
            .parent()
            .and_then(Path::parent)
            .unwrap_or(Path::new("."))
            .join("Oqim")
            .join("settings.txt");
        (
            fs::read_to_string(old)
                .map(|s| Self::migrate(&s))
                .unwrap_or_default(),
            !existed,
        )
    }
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(root) = path.parent() {
            fs::create_dir_all(root)?;
        }
        let tmp = path.with_extension("new");
        {
            use std::io::Write;
            let mut f = fs::File::create(&tmp)?;
            f.write_all(&serde_json::to_vec_pretty(self)?)?;
            // Flush to disk before the rename, so a power cut cannot leave a
            // truncated prefs.json behind.
            f.sync_all()?;
        }
        if Self::read(path).is_some() {
            let _ = fs::copy(path, path.with_extension("bak"));
        }
        fs::rename(tmp, path)
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Page {
    #[default]
    Closed,
    Home,
    Apps,
    Focus,
    Music,
    Center,
    Calendar,
    Settings,
    Themes,
    Mode,
    City,
    Power,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Act {
    #[default]
    Idle,
    Go(Page),
    Run(usize),
    Pin(usize),
    SearchFiles,
    Clear,
    Scan,
    Scroll(i32),
    Today,
    Task(usize),
    Remove(usize),
    Add,
    Filter(usize),
    Clock(usize),
    Reset,
    Start,
    Theme(usize),
    Mode(usize),
    City(Option<usize>),
    Speed(usize),
    Size(usize),
    Blur(usize),
    Glass,
    FocusLen(i32),
    Toggle(usize),
    Link(&'static str),
    Power(usize),
    Quit,
    Media(i32),
    Volume,
    Mute,
    Light,
    Seek,
    Input,
}
#[derive(Clone, Debug)]
pub struct Item {
    pub key: String,
    pub label: String,
    pub search: String,
}
impl Item {
    pub fn new(key: &str, label: &str) -> Self {
        Self {
            label: label.into(),
            key: key.into(),
            search: label.to_lowercase(),
        }
    }
}
#[derive(Default, Debug, Clone, Copy)]
pub struct Clock {
    pub y: i32,
    pub m: i32,
    pub d: i32,
    pub wd: usize,
    pub h: u16,
    pub min: u16,
}
impl Clock {
    pub fn time(&self) -> String {
        format!("{:02}:{:02}", self.h, self.min)
    }
    pub fn date(&self) -> String {
        format!("{}-{}", self.d, MONTH[(self.m - 1).clamp(0, 11) as usize])
    }
    pub fn calendar(&self, delta: i32) -> (i32, i32, i32, i32) {
        let n = self.y * 12 + self.m - 1 + delta;
        let y = n / 12;
        let m = n % 12 + 1;
        let z = if m < 3 { y - 1 } else { y };
        let offset = (z + z / 4 - z / 100
            + z / 400
            + [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4][m as usize - 1]
            + 7)
            % 7;
        let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
        (
            y,
            m,
            offset,
            match m {
                2 if leap => 29,
                2 => 28,
                4 | 6 | 9 | 11 => 30,
                _ => 31,
            },
        )
    }
}
#[derive(Default)]
pub struct Audio {
    pub title: String,
    pub playing: bool,
    pub pos: u32,
    pub len: u32,
}
#[derive(Default, Clone, Copy)]
pub struct Metrics {
    pub cpu: Option<u32>,
    pub mem: Option<u32>,
    pub disk: Option<u32>,
    pub battery: Option<u32>,
    pub volume: Option<u32>,
    pub mute: bool,
    pub light: Option<u32>,
}
#[derive(Default)]
pub struct Model {
    pub p: Prefs,
    pub page: Page,
    pub timer: usize,
    pub left: u32,
    pub deadline: Option<u64>,
    pub filter: usize,
    pub scroll: usize,
    pub month: i32,
    pub query: String,
    pub draft: String,
    pub selection: usize,
    pub apps: Vec<Item>,
    pub stats: Metrics,
    pub audio: Audio,
    pub now: Clock,
    pub user: String,
    pub weather: Option<(i32, i32)>,
    pub fetching: bool,
    pub scanning: bool,
    pub note: String,
    pub until: u64,
}
impl Model {
    pub fn new(p: Prefs) -> Self {
        let left = p.focus * 60;
        Self {
            p,
            left,
            apps: BUILT.iter().map(|a| Item::new(a.0, a.1)).collect(),
            user: "Glassify".into(),
            ..Self::default()
        }
    }
    pub fn open(&mut self, page: Page) {
        self.page = page;
        self.scroll = 0;
        self.selection = 0;
        self.month = 0;
        self.query.clear();
        self.note.clear()
    }
    pub fn tell(&mut self, s: &str, now: u64) {
        self.note = s.into();
        self.until = now + 3000
    }
    pub fn cap(&self) -> u32 {
        [self.p.focus, 5, 15][self.timer] * 60
    }
    pub fn tick(&mut self, now: u64) -> bool {
        if let Some(end) = self.deadline {
            self.left = end.saturating_sub(now).div_ceil(1000) as u32;
            if self.left == 0 {
                self.deadline = None;
                return true;
            }
        }
        false
    }
    pub fn tasks(&self) -> Vec<usize> {
        self.p
            .tasks
            .iter()
            .enumerate()
            .filter(|(_, t)| self.filter == 0 || t.1 == (self.filter == 2))
            .map(|(i, _)| i)
            .collect()
    }
    pub fn pins(&self) -> Vec<usize> {
        self.p
            .pins
            .iter()
            .filter_map(|key| self.apps.iter().position(|a| &a.key == key))
            .collect()
    }
    pub fn matches(&self) -> Vec<usize> {
        let q = self.query.trim().to_lowercase();
        let (mut a, mut b) = (vec![], vec![]);
        for (i, item) in self.apps.iter().enumerate() {
            if item.search.starts_with(&q) {
                a.push(i)
            } else if item.search.contains(&q) {
                b.push(i)
            }
        }
        a.extend(b);
        a
    }
    pub fn input(&mut self, t: &str) {
        let (s, limit) = match self.page {
            Page::Apps => {
                self.selection = 0;
                self.scroll = 0;
                (&mut self.query, 80)
            }
            Page::Focus => (&mut self.draft, 160),
            _ => return,
        };
        for c in t.chars() {
            if c == '\u{8}' {
                s.pop();
            } else if !c.is_control() && s.chars().count() < limit {
                s.push(c)
            }
        }
    }
    pub fn change(&mut self, a: Act, now: u64) {
        use Act::*;
        match a {
            Go(pg) => self.open(pg),
            Clear => {
                self.query.clear();
                self.draft.clear();
                self.scroll = 0;
                self.selection = 0;
            }
            Pin(i) => {
                if let Some(item) = self.apps.get(i) {
                    if let Some(k) = self.p.pins.iter().position(|s| *s == item.key) {
                        self.p.pins.remove(k);
                        self.tell("Paneldan olindi", now)
                    } else if self.p.pins.len() < 8 {
                        self.p.pins.push(item.key.clone());
                        self.tell("Panelga qo‘shildi", now)
                    } else {
                        self.tell("Panelda 8 ta joy bor", now)
                    }
                }
            }
            Scroll(step) => match self.page {
                Page::Apps => {
                    self.selection = (self.selection as i32 + step)
                        .clamp(0, self.matches().len().saturating_sub(1) as i32)
                        as usize;
                    self.scroll = self.selection / 24 * 24
                }
                Page::Calendar => self.month = (self.month + step.signum()).clamp(-120, 120),
                Page::Focus => {
                    self.scroll = (self.scroll as i32 + step)
                        .clamp(0, self.tasks().len().saturating_sub(5) as i32)
                        as usize
                }
                _ => {}
            },
            Today => self.month = 0,
            Add => {
                let t = self.draft.trim();
                if !t.is_empty() && self.p.tasks.len() < 500 {
                    self.p.tasks.insert(0, (t.into(), false));
                    self.draft.clear();
                    self.filter = 0;
                    self.scroll = 0
                } else {
                    self.tell(
                        if t.is_empty() {
                            "Avval vazifani yozing"
                        } else {
                            "Ro‘yxat to‘ldi"
                        },
                        now,
                    )
                }
            }
            Task(i) => {
                if let Some(t) = self.p.tasks.get_mut(i) {
                    t.1 = !t.1
                }
                self.change(Scroll(0), now)
            }
            Remove(i) => {
                if i < self.p.tasks.len() {
                    self.p.tasks.remove(i);
                }
                self.change(Scroll(0), now)
            }
            Filter(i) => {
                self.filter = i;
                self.scroll = 0
            }
            Clock(i) => {
                self.timer = i;
                self.change(Reset, now)
            }
            Reset => {
                self.deadline = None;
                self.left = self.cap()
            }
            Start => {
                if self.deadline.is_some() {
                    self.tick(now);
                    self.deadline = None
                } else {
                    if self.left == 0 {
                        self.left = self.cap()
                    }
                    self.deadline = Some(now + 1000 * self.left as u64)
                }
            }
            Theme(i) => {
                self.p.theme = i;
                self.p.system_bg = false
            }
            Mode(i) => {
                self.p.mode = i;
                self.open(if i == 1 { Page::Focus } else { Page::Closed })
            }
            City(i) => {
                self.p.city = i;
                self.weather = None;
                self.fetching = i.is_some();
                self.open(Page::Home)
            }
            Speed(i) => self.p.speed = i,
            Size(i) => self.p.size = i,
            Blur(i) => self.p.blur = i,
            FocusLen(d) => {
                self.p.focus = (self.p.focus as i32 + d).clamp(5, 90) as u32;
                if self.timer == 0 && self.deadline.is_none() {
                    self.left = self.cap()
                }
            }
            Toggle(i) => {
                let b = match i {
                    0 => &mut self.p.startup,
                    1 => &mut self.p.top,
                    2 => &mut self.p.widget,
                    3 => &mut self.p.dock,
                    4 => &mut self.p.island,
                    5 => &mut self.p.system_bg,
                    _ => return,
                };
                *b = !*b;
            }
            _ => {}
        }
    }
}
pub fn counter(s: u32) -> String {
    format!("{:02}:{:02}", s / 60, s % 60)
}
pub fn calc(v: &str) -> Option<String> {
    let v = v.trim().replace(' ', "").replace(',', ".");
    let (i, c) = v
        .char_indices()
        .skip(1)
        .find(|(_, c)| "+-*/×÷".contains(*c))?;
    let (a, b) = (
        v[..i].parse::<f64>().ok()?,
        v[i + c.len_utf8()..].parse::<f64>().ok()?,
    );
    let z = match c {
        '+' => a + b,
        '-' => a - b,
        '*' | '×' => a * b,
        _ if b != 0. => a / b,
        _ => return Some("Nolga bo‘lib bo‘lmaydi".into()),
    };
    z.is_finite().then(|| {
        format!(
            "= {}",
            format!("{z:.8}")
                .trim_end_matches('0')
                .trim_end_matches('.')
        )
    })
}
pub fn ease(t: f32) -> f32 {
    1. - (1. - t.clamp(0., 1.)).powi(3)
}
pub fn login_value(path: &str) -> Option<String> {
    let v = format!("\"{path}\" --login");
    (!path.contains(['"', '\0']) && !path.is_empty() && v.encode_utf16().count() < 260).then_some(v)
}
