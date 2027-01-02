use super::*;
use std::cell::RefCell;
use std::ffi::c_void;
use windows_sys::Win32::UI::Accessibility::HWINEVENTHOOK;
pub const TRAY: u32 = WM_APP + 10;
pub const WAKE: u32 = WM_APP + 11;
pub const RESULT: u32 = WM_APP + 12;
pub const FOREGROUND: u32 = WM_APP + 13;
pub type Event = (HWND, u32, usize, isize);
// WndProc never borrows the UI state. Modal dialogs and synchronous native messages
// may reenter it while the main loop is rendering.
thread_local! {static QUEUE:RefCell<Vec<Event>>=const {RefCell::new(Vec::new())};}
// The cursor chosen for the last hit test. WM_SETCURSOR reuses it, so Windows
// does not reset it to the class arrow on every move.
pub static CURSOR: std::sync::atomic::AtomicPtr<c_void> =
    std::sync::atomic::AtomicPtr::new(std::ptr::null_mut());
// Called by Windows when another window comes to the front. Queued like any
// other message, so the main loop can bring the widgets back after Win+D.
pub unsafe extern "system" fn foreground(
    _: HWINEVENTHOOK,
    _: u32,
    h: HWND,
    object: i32,
    _: i32,
    _: u32,
    _: u32,
) {
    if object == OBJID_WINDOW {
        QUEUE.with(|q| q.borrow_mut().push((null_mut(), FOREGROUND, h as usize, 0)));
    }
}
pub unsafe fn is_desktop(h: HWND) -> bool {
    let mut name = [0u16; 32];
    let n = GetClassNameW(h, name.as_mut_ptr(), name.len() as i32);
    let name = String::from_utf16_lossy(&name[..n.max(0) as usize]);
    name == "WorkerW" || name == "Progman"
}
pub fn events() -> Vec<Event> {
    QUEUE.with(|q| std::mem::take(&mut *q.borrow_mut()))
}
pub unsafe extern "system" fn proc(h: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    match msg {
        WM_ERASEBKGND => return 1,
        WM_SETCURSOR if (lp & 0xffff) as u32 == HTCLIENT => {
            let c = CURSOR.load(std::sync::atomic::Ordering::Relaxed);
            SetCursor(if c.is_null() {
                LoadCursorW(null_mut(), IDC_ARROW)
            } else {
                c
            });
            return 1;
        }
        WM_MOUSEACTIVATE => {
            return if GetWindowLongW(h, GWL_EXSTYLE) as u32 & WS_EX_NOACTIVATE != 0 {
                MA_NOACTIVATE
            } else {
                MA_ACTIVATE
            } as isize
        }
        WM_MOUSEMOVE
        | WM_MOUSELEAVE
        | WM_LBUTTONDOWN
        | WM_LBUTTONUP
        | WM_RBUTTONUP
        | WM_MOUSEWHEEL
        | WM_CAPTURECHANGED
        | WM_HOTKEY
        | WM_KEYDOWN
        | WM_CHAR
        | WM_CLOSE
        | WM_DISPLAYCHANGE
        | WM_SETTINGCHANGE
        | TRAY
        | WAKE
        | WM_ACTIVATE
        | 0xc000..=0xffff => {
            QUEUE.with(|q| q.borrow_mut().push((h, msg, wp, lp)));
            if msg == WM_ACTIVATE || msg >= 0xc000 {
                return DefWindowProcW(h, msg, wp, lp);
            }
            return 0;
        }
        RESULT => return 0,
        _ => {}
    }
    DefWindowProcW(h, msg, wp, lp)
}
pub unsafe fn create(class: &str, hinst: HINSTANCE, host: bool, popup: bool) -> HWND {
    let style = WS_EX_TOOLWINDOW
        | if host { 0 } else { WS_EX_LAYERED }
        | if popup || host { 0 } else { WS_EX_NOACTIVATE };
    CreateWindowExW(
        style,
        wide(class).as_ptr(),
        wide("Glassify").as_ptr(),
        WS_POPUP,
        0,
        0,
        1,
        1,
        null_mut(),
        null_mut(),
        hinst,
        null(),
    )
}
pub unsafe fn register(name: &str, h: HINSTANCE, icon: HICON) -> bool {
    let n = wide(name);
    let mut wc = zeroed::<WNDCLASSW>();
    wc.hInstance = h;
    wc.lpfnWndProc = Some(proc);
    wc.lpszClassName = n.as_ptr();
    wc.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
    wc.hIcon = icon;
    RegisterClassW(&wc) != 0
}
pub struct Dib {
    dc: HDC,
    old: HGDIOBJ,
    bmp: HBITMAP,
    bits: *mut c_void,
    w: i32,
    h: i32,
}
impl Dib {
    unsafe fn new(w: i32, h: i32) -> Option<Self> {
        let mut bi = zeroed::<BITMAPINFO>();
        bi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        bi.bmiHeader.biWidth = w;
        bi.bmiHeader.biHeight = -h;
        bi.bmiHeader.biPlanes = 1;
        bi.bmiHeader.biBitCount = 32;
        let mut bits = null_mut();
        let dc = CreateCompatibleDC(null_mut());
        if dc.is_null() {
            return None;
        }
        let bmp = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        if bmp.is_null() {
            DeleteDC(dc);
            return None;
        }
        let old = SelectObject(dc, bmp);
        Some(Self {
            dc,
            bmp,
            old,
            bits,
            w,
            h,
        })
    }
    unsafe fn paint(&self, h: HWND, x: i32, y: i32, alpha: u8) {
        let pt = POINT { x, y };
        let size = SIZE {
            cx: self.w,
            cy: self.h,
        };
        let src = POINT { x: 0, y: 0 };
        let op = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: alpha,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        UpdateLayeredWindow(h, null_mut(), &pt, &size, self.dc, &src, 0, &op, ULW_ALPHA);
    }
}
impl Drop for Dib {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            DeleteObject(self.bmp);
            DeleteDC(self.dc);
        }
    }
}
pub struct Layer {
    pub h: HWND,
    pub shown: bool,
    pub dirty: bool,
    pub raise: bool,
    pub mo: Motion,
    pub base: Base,
    pub last: u64,
    pub anim: bool,
    pub opening: Option<u64>,
    pub x: i32,
    pub y: i32,
    pub hits: Vec<Hit>,
    dib: Option<Dib>,
}
impl Layer {
    pub fn new(h: HWND) -> Self {
        Self {
            h,
            shown: false,
            dirty: true,
            raise: true,
            mo: Motion::default(),
            base: Base::default(),
            last: 0,
            anim: false,
            opening: None,
            x: 0,
            y: 0,
            hits: vec![],
            dib: None,
        }
    }
    pub fn hit(&self, x: i32, y: i32) -> Hit {
        self.hits
            .iter()
            .rev()
            .find(|z| inside(z.b, x, y))
            .copied()
            .unwrap_or_default()
    }
    pub fn hover(&mut self, a: Act, ms: u64) {
        if self.mo.to == a {
            return;
        }
        self.mo.from = self.mo.to;
        self.mo.to = a;
        self.mo.phase = 0.;
        self.last = ms;
        self.anim = true;
        self.dirty = true;
        self.mo.toggle = None;
    }
    pub unsafe fn present(
        &mut self,
        i: usize,
        m: &Model,
        desk: RECT,
        s: f32,
        art: &mut Art,
        ms: u64,
    ) {
        let screen = (desk.right - desk.left, desk.bottom - desk.top);
        let duration = m.p.motion();
        if self.anim {
            let t = if duration == 0 {
                1.
            } else {
                ms.saturating_sub(self.last) as f32 / (duration as f32 * 0.8)
            };
            self.mo.phase = ease(t);
            self.dirty = true;
            if t >= 1. {
                self.anim = false;
                self.mo.toggle = None;
            }
        }
        let changed = self.dirty;
        if changed {
            self.dirty = false;
            let Some((x, y, f)) = draw(art, &mut self.base, m, i, screen, s, self.mo) else {
                if self.shown {
                    ShowWindow(self.h, SW_HIDE);
                }
                self.shown = false;
                self.opening = None;
                self.mo = Motion::default();
                self.anim = false;
                self.hits.clear();
                return;
            };
            self.hits = f.hits;
            self.x = desk.left + x;
            self.y = desk.top + y;
            if self.dib.as_ref().map(|d| (d.w, d.h)) != Some((f.w, f.h)) {
                self.dib = Dib::new(f.w, f.h)
            }
            if let Some(dib) = &self.dib {
                std::ptr::copy_nonoverlapping(f.pix.as_ptr(), dib.bits.cast::<u32>(), f.pix.len());
            }
        }
        if self.dib.is_none() || (!self.shown && !changed) {
            return;
        }
        if !self.shown && duration > 0 {
            self.opening = Some(ms);
        }
        let mut alpha = 255;
        let mut dy = 0;
        if let Some(t0) = self.opening {
            let t = if duration > 0 {
                ms.saturating_sub(t0) as f32 / duration as f32
            } else {
                1.
            };
            let a = ease(t);
            alpha = (60. + 195. * a) as u8;
            dy = ((1. - a) * s * if i < DOCK { -9. } else { 14. }) as i32;
            if t >= 1. {
                self.opening = None
            }
        }
        if let Some(d) = &self.dib {
            d.paint(self.h, self.x, self.y + dy, alpha);
        }
        if self.raise || !self.shown {
            self.raise = false;
            let top = m.p.top || i == POP;
            if !top && (GetWindowLongW(self.h, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST) != 0 {
                SetWindowPos(
                    self.h,
                    HWND_NOTOPMOST,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                );
            }
            SetWindowPos(
                self.h,
                if top { HWND_TOPMOST } else { HWND_TOP },
                0,
                0,
                0,
                0,
                SWP_SHOWWINDOW | SWP_NOSIZE | SWP_NOMOVE | SWP_NOACTIVATE,
            );
            self.shown = true;
        }
    }
}
pub unsafe fn work() -> RECT {
    let mut r = zeroed::<RECT>();
    if SystemParametersInfoW(SPI_GETWORKAREA, 0, (&mut r as *mut RECT).cast(), 0) == 0 {
        r.right = GetSystemMetrics(SM_CXSCREEN);
        r.bottom = GetSystemMetrics(SM_CYSCREEN)
    }
    r
}
pub unsafe fn scale(r: RECT, p: &Prefs) -> f32 {
    let sc = (GetDpiForSystem() as f32 / 96.) * [0.87, 1., 1.15][p.size];
    sc.min((r.right - r.left) as f32 / 1000.)
        .min((r.bottom - r.top) as f32 / 704.)
        .clamp(0.45, 2.5)
}
// Read shell icons in a worker. Only the requested page and the dock are queued.
pub unsafe fn extract(files: Vec<String>) -> Vec<(String, Vec<u32>)> {
    let mut icons = Vec::new();
    let Some(dib) = Dib::new(40, 40) else {
        return icons;
    };
    for path in files {
        let mut si = zeroed::<SHFILEINFOW>();
        let text = wide(&path);
        let mut pid = null_mut();
        if path.starts_with("::") || path.starts_with("shell:") {
            SHParseDisplayName(text.as_ptr(), null_mut(), &mut pid, 0, null_mut());
        }
        let flags = SHGFI_ICON | SHGFI_LARGEICON | if !pid.is_null() { SHGFI_PIDL } else { 0 };
        let ok = SHGetFileInfoW(
            if !pid.is_null() {
                pid.cast()
            } else {
                text.as_ptr()
            },
            0,
            &mut si,
            size_of::<SHFILEINFOW>() as u32,
            flags,
        );
        if !pid.is_null() {
            windows_sys::Win32::System::Com::CoTaskMemFree(pid.cast());
        }
        let mut pixels = vec![];
        if ok != 0 && !si.hIcon.is_null() {
            std::ptr::write_bytes(dib.bits.cast::<u32>(), 0, 1600);
            if DrawIconEx(dib.dc, 0, 0, si.hIcon, 40, 40, 0, null_mut(), DI_NORMAL) != 0 {
                GdiFlush();
                pixels = std::slice::from_raw_parts(dib.bits.cast::<u32>(), 1600).to_vec();
                if pixels.iter().all(|v| v >> 24 == 0) {
                    for v in &mut pixels {
                        if *v != 0 {
                            *v |= 0xff000000
                        }
                    }
                }
            }
            DestroyIcon(si.hIcon);
        }
        icons.push((path, pixels));
    }
    icons
}
