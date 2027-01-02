use super::*;
use std::{
    collections::HashSet,
    fs,
    os::windows::fs::MetadataExt,
    path::{Path, PathBuf},
};
use windows::{
    core::{w, BSTR, PWSTR, VARIANT},
    Win32::{
        Media::Audio::{Endpoints::IAudioEndpointVolume, *},
        System::{Com::*, Wmi::*},
        UI::Shell as shell,
    },
};
use windows_sys::Win32::{
    Networking::WinHttp::*,
    Storage::FileSystem::GetDiskFreeSpaceExW,
    System::{Power::*, Registry::*, Shutdown::*, SystemInformation::*, Threading::GetSystemTimes},
};
pub fn app_path() -> PathBuf {
    std::env::current_exe().unwrap_or_default()
}
// True when the EXE runs from the temp copy that Explorer makes of a ZIP.
pub fn from_temp() -> bool {
    let exe = app_path().to_string_lossy().to_lowercase();
    let tmp = std::env::temp_dir().to_string_lossy().to_lowercase();
    // The temp path can come back in short 8.3 form, so also look for the
    // usual folder name.
    exe.contains("\\appdata\\local\\temp\\")
        || (!tmp.is_empty() && exe.starts_with(tmp.trim_end_matches('\\')))
}
pub fn storage() -> PathBuf {
    // Without LOCALAPPDATA a relative path would land in System32 at sign-in.
    std::env::var_os("LOCALAPPDATA")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("USERPROFILE").map(|u| PathBuf::from(u).join("AppData").join("Local"))
        })
        .unwrap_or_else(std::env::temp_dir)
        .join("Glassify")
        .join("prefs.json")
}
// If Glassify ever crashes, write what happened to xato.log next to prefs.json
// and start it again quietly. A copy that was itself restarted and crashes again
// within 30 seconds is not restarted, so a fault cannot loop forever.
// The controller window, so a crash can take its tray icon down.
pub static HOST_WINDOW: std::sync::atomic::AtomicPtr<std::ffi::c_void> =
    std::sync::atomic::AtomicPtr::new(std::ptr::null_mut());
pub fn keep_alive(restarted: bool) {
    let started = std::time::Instant::now();
    std::panic::set_hook(Box::new(move |info| {
        let log = storage().with_file_name("xato.log");
        if let Some(dir) = log.parent() {
            let _ = fs::create_dir_all(dir);
        }
        let old = fs::read_to_string(&log).unwrap_or_default();
        let mut lines: Vec<&str> = old.lines().collect();
        let start = lines.len().saturating_sub(49);
        lines.drain(..start);
        let mut d = unsafe { zeroed::<SYSTEMTIME>() };
        unsafe { GetLocalTime(&mut d) };
        let text = info.to_string().replace(['\r', '\n'], " | ");
        let entry = format!(
            "{:04}-{:02}-{:02} {:02}:{:02}:{:02}  Glassify {}  {}",
            d.wYear,
            d.wMonth,
            d.wDay,
            d.wHour,
            d.wMinute,
            d.wSecond,
            env!("CARGO_PKG_VERSION"),
            text
        );
        lines.push(&entry);
        let _ = fs::write(&log, lines.join("\r\n") + "\r\n");
        unsafe {
            let host = HOST_WINDOW.load(std::sync::atomic::Ordering::Relaxed);
            if !host.is_null() {
                let mut tray = zeroed::<NOTIFYICONDATAW>();
                tray.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
                tray.hWnd = host;
                tray.uID = 1;
                Shell_NotifyIconW(NIM_DELETE, &tray);
            }
        }
        if !(restarted && started.elapsed().as_secs() < 30) {
            if let Ok(exe) = std::env::current_exe() {
                let _ = std::process::Command::new(exe)
                    .args(["--login", "--restart"])
                    .spawn();
            }
        }
        // End at once, so no error dialog holds this copy open and the new copy
        // can start.
        unsafe {
            windows_sys::Win32::System::Threading::TerminateProcess(
                windows_sys::Win32::System::Threading::GetCurrentProcess(),
                3,
            )
        };
    }));
}
const KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
// Task Manager and Settings -> Apps -> Startup keep the Run value and mark it as
// disabled here instead. An odd first byte means "disabled".
unsafe fn startup_disabled() -> bool {
    let mut buf = [0u8; 64];
    let mut len = buf.len() as u32;
    RegGetValueW(
        HKEY_CURRENT_USER,
        wide(APPROVED).as_ptr(),
        wide("Glassify").as_ptr(),
        RRF_RT_REG_BINARY,
        null_mut(),
        buf.as_mut_ptr().cast(),
        &mut len,
    ) == 0
        && len > 0
        && buf[0] & 1 == 1
}
pub unsafe fn startup_state() -> Option<String> {
    if startup_disabled() {
        return None;
    }
    let mut buf = [0u16; 1024];
    let mut len = 2048;
    let status = RegGetValueW(
        HKEY_CURRENT_USER,
        wide(KEY).as_ptr(),
        wide("Glassify").as_ptr(),
        RRF_RT_REG_SZ,
        null_mut(),
        buf.as_mut_ptr().cast(),
        &mut len,
    );
    if status == 0 {
        Some(decode(&buf))
    } else {
        None
    }
}
pub unsafe fn set_startup(on: bool) -> bool {
    let key = wide(KEY);
    let name = wide("Glassify");
    // Turning it on or off here clears a "disabled" mark left by Task Manager.
    RegDeleteKeyValueW(HKEY_CURRENT_USER, wide(APPROVED).as_ptr(), name.as_ptr());
    if !on {
        let result = RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr());
        return result == 0 || result == 2;
    }
    let Some(cmd) = login_value(&app_path().to_string_lossy()) else {
        return false;
    };
    let data = wide(&cmd);
    RegSetKeyValueW(
        HKEY_CURRENT_USER,
        key.as_ptr(),
        name.as_ptr(),
        REG_SZ,
        data.as_ptr().cast(),
        (data.len() * 2) as u32,
    ) == 0
        && startup_state().as_deref() == Some(cmd.as_str())
}
pub unsafe fn time() -> Clock {
    let mut d = zeroed::<SYSTEMTIME>();
    GetLocalTime(&mut d);
    Clock {
        y: d.wYear as i32,
        m: d.wMonth as i32,
        d: d.wDay as i32,
        wd: d.wDayOfWeek as usize,
        h: d.wHour,
        min: d.wMinute,
    }
}
pub unsafe fn sample(prev: &mut (u64, u64), m: &mut Metrics) {
    let mut p = zeroed::<SYSTEM_POWER_STATUS>();
    m.battery = if GetSystemPowerStatus(&mut p) != 0 && p.BatteryLifePercent <= 100 {
        Some(p.BatteryLifePercent as u32)
    } else {
        None
    };
    let mut mem = zeroed::<MEMORYSTATUSEX>();
    mem.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
    if GlobalMemoryStatusEx(&mut mem) != 0 {
        m.mem = Some(mem.dwMemoryLoad)
    }
    let (mut i, mut k, mut u) = (zeroed(), zeroed(), zeroed());
    if GetSystemTimes(&mut i, &mut k, &mut u) != 0 {
        let num = |v: FILETIME| (v.dwHighDateTime as u64) << 32 | v.dwLowDateTime as u64;
        let idle = num(i);
        let total = num(k) + num(u);
        if prev.0 > 0 && total > prev.0 {
            m.cpu = Some(
                100u64.saturating_sub(idle.saturating_sub(prev.1) * 100 / (total - prev.0)) as u32,
            )
        }
        *prev = (total, idle)
    }
    let (mut total, mut avail) = (0, 0);
    let root = format!("{}\\", std::env::var("SystemDrive").unwrap_or("C:".into()));
    if GetDiskFreeSpaceExW(wide(&root).as_ptr(), null_mut(), &mut total, &mut avail) != 0
        && total > 0
    {
        m.disk = Some((100 - avail * 100 / total) as u32)
    }
}
pub unsafe fn audio(set: Option<u32>, toggle: bool) -> Option<(u32, bool)> {
    let en: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
    let dev = en.GetDefaultAudioEndpoint(eRender, eMultimedia).ok()?;
    let ep: IAudioEndpointVolume = dev.Activate(CLSCTX_ALL, None).ok()?;
    if let Some(v) = set {
        ep.SetMasterVolumeLevelScalar(v.min(100) as f32 / 100., null())
            .ok()?;
        if v > 0 {
            let _ = ep.SetMute(false, null());
        }
    }
    if toggle {
        ep.SetMute(!ep.GetMute().ok()?.as_bool(), null()).ok()?
    }
    Some((
        (ep.GetMasterVolumeLevelScalar().ok()? * 100.).round() as u32,
        ep.GetMute().ok()?.as_bool(),
    ))
}
pub unsafe fn light(value: Option<u32>) -> Option<u32> {
    let loc: IWbemLocator = CoCreateInstance(&WbemLocator, None, CLSCTX_INPROC_SERVER).ok()?;
    let empty = BSTR::new();
    let svc = loc
        .ConnectServer(
            &BSTR::from(r"ROOT\WMI"),
            &empty,
            &empty,
            &empty,
            128,
            &empty,
            None,
        )
        .ok()?;
    CoSetProxyBlanket(
        &svc,
        10,
        0,
        None,
        RPC_C_AUTHN_LEVEL_CALL,
        RPC_C_IMP_LEVEL_IMPERSONATE,
        None,
        EOAC_NONE,
    )
    .ok()?;
    let query = |sql: &str| -> Option<IWbemClassObject> {
        let e = svc
            .ExecQuery(
                &BSTR::from("WQL"),
                &BSTR::from(sql),
                WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY,
                None,
            )
            .ok()?;
        let mut item = [None];
        let mut n = 0;
        e.Next(2200, &mut item, &mut n).ok().ok()?;
        item[0].take()
    };
    if let Some(n) = value {
        let obj = query("SELECT * FROM WmiMonitorBrightnessMethods WHERE Active=TRUE")?;
        let mut path = VARIANT::new();
        obj.Get(w!("__PATH"), 0, &mut path, None, None).ok()?;
        let mut class = None;
        svc.GetObject(
            &BSTR::from("WmiMonitorBrightnessMethods"),
            WBEM_GENERIC_FLAG_TYPE(0),
            None,
            Some(&mut class),
            None,
        )
        .ok()?;
        let mut args = None;
        class?
            .GetMethod(w!("WmiSetBrightness"), 0, &mut args, null_mut())
            .ok()?;
        let input = args?.SpawnInstance(0).ok()?;
        input.Put(w!("Timeout"), 0, &VARIANT::from(0i32), 0).ok()?;
        input
            .Put(
                w!("Brightness"),
                0,
                &VARIANT::from(n.clamp(1, 100) as u8),
                0,
            )
            .ok()?;
        let mut output = None;
        svc.ExecMethod(
            &BSTR::try_from(&path).ok()?,
            &BSTR::from("WmiSetBrightness"),
            WBEM_GENERIC_FLAG_TYPE(0),
            None,
            &input,
            Some(&mut output),
            None,
        )
        .ok()?;
        let mut code = VARIANT::new();
        output?
            .Get(w!("ReturnValue"), 0, &mut code, None, None)
            .ok()?;
        if u32::try_from(&code).ok()? != 0 {
            return None;
        }
    }
    let o = query("SELECT * FROM WmiMonitorBrightness WHERE Active=TRUE")?;
    let mut v = VARIANT::new();
    o.Get(w!("CurrentBrightness"), 0, &mut v, None, None).ok()?;
    u32::try_from(&v).ok().filter(|n| *n <= 100)
}
pub unsafe fn take(p: PWSTR) -> String {
    let s = p.to_string().unwrap_or_default();
    CoTaskMemFree(Some(p.0.cast()));
    s
}
unsafe fn known(id: &windows::core::GUID) -> String {
    shell::SHGetKnownFolderPath(id, shell::KF_FLAG_DEFAULT, None)
        .map(|p| take(p))
        .unwrap_or_default()
}
fn walk(dir: &Path, n: usize, add: &mut impl FnMut(String, String)) {
    if let Ok(files) = fs::read_dir(dir) {
        for f in files.flatten().take(3500) {
            let file = f.path();
            if file
                .extension()
                .is_some_and(|a| a.eq_ignore_ascii_case("lnk"))
            {
                if let Some(t) = file.file_stem() {
                    add(
                        t.to_string_lossy().into_owned(),
                        file.to_string_lossy().into_owned(),
                    )
                }
            } else if n > 0
                && f.metadata()
                    .is_ok_and(|m| m.is_dir() && m.file_attributes() & 0x400 == 0)
            {
                walk(&file, n - 1, add)
            }
        }
    }
}
pub unsafe fn scan() -> Vec<Item> {
    let mut items = Vec::new();
    let mut names = HashSet::new();
    let mut add = |label: String, key: String| {
        if !label.is_empty()
            && !key.is_empty()
            && items.len() < 3500
            && names.insert(label.to_lowercase())
        {
            items.push(Item::new(&key, &label))
        }
    };
    for (id, depth) in [
        (shell::FOLDERID_Programs, 6),
        (shell::FOLDERID_CommonPrograms, 6),
        (shell::FOLDERID_Desktop, 0),
        (shell::FOLDERID_PublicDesktop, 0),
    ] {
        let path = known(&id);
        if !path.is_empty() {
            walk(Path::new(&path), depth, &mut add)
        }
    }
    if let Ok(root) = shell::SHGetKnownFolderItem::<_, shell::IShellItem>(
        &shell::FOLDERID_AppsFolder,
        shell::KF_FLAG_DEFAULT,
        None,
    ) {
        if let Ok(list) =
            root.BindToHandler::<_, shell::IEnumShellItems>(None, &shell::BHID_EnumItems)
        {
            loop {
                let mut batch = [None];
                if list.Next(&mut batch, None).is_err() {
                    break;
                }
                let Some(it) = batch[0].take() else { break };
                let label = it
                    .GetDisplayName(shell::SIGDN_NORMALDISPLAY)
                    .map(|p| take(p))
                    .unwrap_or_default();
                let mut key = it
                    .GetDisplayName(shell::SIGDN_DESKTOPABSOLUTEPARSING)
                    .map(|p| take(p))
                    .unwrap_or_default();
                if key.is_empty() {
                    continue;
                }
                if !key.contains(':') {
                    key = format!("shell:AppsFolder\\{key}")
                }
                add(label, key)
            }
        }
    }
    items.sort_unstable_by(|a, b| a.search.cmp(&b.search));
    items
}
pub unsafe fn wallpaper() -> Option<image::RgbImage> {
    let mut path = [0u16; 1024];
    if SystemParametersInfoW(
        SPI_GETDESKWALLPAPER,
        path.len() as u32,
        path.as_mut_ptr().cast(),
        0,
    ) == 0
    {
        return None;
    }
    let path = decode(&path);
    if path.starts_with(r"\\") || fs::metadata(&path).ok()?.len() > 40_000_000 {
        return None;
    }
    let mut reader = image::ImageReader::open(path)
        .ok()?
        .with_guessed_format()
        .ok()?;
    let mut limits = image::Limits::default();
    limits.max_alloc = Some(170_000_000);
    limits.max_image_width = Some(10000);
    limits.max_image_height = Some(10000);
    reader.limits(limits);
    reader.decode().ok().map(|im| {
        im.resize_to_fill(480, 270, image::imageops::FilterType::Triangle)
            .into_rgb8()
    })
}
pub unsafe fn shell_open(t: &str, arg: Option<&str>) -> bool {
    shell_run(t, arg, SW_SHOWNORMAL)
}
unsafe fn shell_run(t: &str, arg: Option<&str>, show: SHOW_WINDOW_CMD) -> bool {
    let t = wide(t);
    let arg = arg.map(wide);
    (ShellExecuteW(
        null_mut(),
        null(),
        t.as_ptr(),
        arg.as_ref().map_or(null(), |a| a.as_ptr()),
        null(),
        show,
    ) as isize)
        > 32
}
fn sys(exe: &str) -> String {
    format!(
        r"{}\System32\{exe}",
        std::env::var("SystemRoot").unwrap_or(r"C:\Windows".into())
    )
}
pub unsafe fn run_item(key: &str) -> bool {
    let path = match key {
        "@files" => known(&shell::FOLDERID_Windows) + r"\explorer.exe",
        "@web" => "https://www.google.com/".into(),
        "@notes" => sys("notepad.exe"),
        "@calc" => sys("calc.exe"),
        "@snip" => "ms-screenclip:".into(),
        "@settings" => "ms-settings:".into(),
        "@paint" => sys("mspaint.exe"),
        "@terminal" => sys("cmd.exe"),
        "@taskmgr" => sys("Taskmgr.exe"),
        "@docs" => known(&shell::FOLDERID_Documents),
        "@downs" => known(&shell::FOLDERID_Downloads),
        "@control" => sys("control.exe"),
        _ => key.to_owned(),
    };
    if path.starts_with("::") || path.starts_with("shell:") {
        return shell_open(
            &sys("..\\explorer.exe"),
            Some(&format!("\"{}\"", path.replace('"', ""))),
        );
    }
    !path.is_empty() && shell_open(&path, None)
}
pub unsafe fn link(name: &str) -> bool {
    shell_open(
        match name {
            "wifi" => "ms-settings:network-wifi",
            "bt" => "ms-settings:bluetooth",
            "display" => "ms-settings:display",
            "sound" => "ms-settings:sound",
            "hotspot" => "ms-settings:network-mobilehotspot",
            "personal" => "ms-settings:personalization-background",
            "weather" => "https://open-meteo.com/",
            "walls" => {
                return shell_open(&app_path().with_file_name("Fonlar").to_string_lossy(), None)
            }
            _ => "ms-settings:",
        },
        None,
    )
}
pub unsafe fn power(i: usize) -> bool {
    match i {
        0 => LockWorkStation() != 0,
        1 => ExitWindowsEx(EWX_LOGOFF, 0) != 0,
        2 => SetSuspendState(0, 0, 0) != 0,
        // Hidden, so no black console window flashes before the restart.
        3 | 4 => shell_run(
            &sys("shutdown.exe"),
            Some(if i == 3 { "/r /t 0" } else { "/s /t 0" }),
            SW_HIDE,
        ),
        _ => false,
    }
}
pub unsafe fn search(q: &str) -> bool {
    let mut url = "search-ms:query=".to_string();
    for b in q.trim().bytes() {
        if b.is_ascii_alphanumeric() {
            url.push(b as char)
        } else {
            url.push_str(&format!("%{b:02X}"))
        }
    }
    shell_open(&url, None)
}
struct Http(*mut std::ffi::c_void);
impl Drop for Http {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                WinHttpCloseHandle(self.0);
            }
        }
    }
}
pub unsafe fn forecast(i: usize) -> Option<(i32, i32)> {
    let (lat, lon) = CITIES[i].1.split_once(',')?;
    let path = wide(&format!(
        "/v1/forecast?latitude={lat}&longitude={lon}&current=temperature_2m,weather_code"
    ));
    let session = Http(WinHttpOpen(
        wide("Glassify/2.0").as_ptr(),
        WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
        null(),
        null(),
        0,
    ));
    if session.0.is_null() {
        return None;
    }
    WinHttpSetTimeouts(session.0, 3000, 3000, 4000, 4000);
    let con = Http(WinHttpConnect(
        session.0,
        wide("api.open-meteo.com").as_ptr(),
        443,
        0,
    ));
    if con.0.is_null() {
        return None;
    }
    let req = Http(WinHttpOpenRequest(
        con.0,
        wide("GET").as_ptr(),
        path.as_ptr(),
        null(),
        null(),
        null(),
        WINHTTP_FLAG_SECURE,
    ));
    if req.0.is_null()
        || WinHttpSendRequest(req.0, null(), 0, null(), 0, 0, 0) == 0
        || WinHttpReceiveResponse(req.0, null_mut()) == 0
    {
        return None;
    }
    let mut data = vec![];
    let mut buf = [0u8; 4096];
    let mut n = 0;
    while data.len() < 65536
        && WinHttpReadData(req.0, buf.as_mut_ptr().cast(), 4096, &mut n) != 0
        && n != 0
    {
        data.extend_from_slice(&buf[..n as usize])
    }
    let json: serde_json::Value = serde_json::from_slice(&data).ok()?;
    let v = json.get("current")?;
    Some((
        v["temperature_2m"].as_f64()?.round() as i32,
        v["weather_code"].as_f64()? as i32,
    ))
}
