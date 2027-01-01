use super::*;
use windows_sys::Win32::{Media::Multimedia::mciSendStringW, UI::Controls::Dialogs::*};
unsafe fn send(cmd: &str) -> Option<String> {
    let mut out = [0; 64];
    (mciSendStringW(wide(cmd).as_ptr(), out.as_mut_ptr(), 64, null_mut()) == 0)
        .then(|| decode(&out))
}
#[derive(Default)]
pub struct Player {
    pub list: Vec<String>,
    pub index: usize,
}
impl Player {
    pub unsafe fn load(&mut self, hw: HWND, a: &mut Audio) -> bool {
        let mut buf = vec![0u16; 65536];
        let mut p = zeroed::<OPENFILENAMEW>();
        let filter = wide("Musiqa (MP3, WAV)\0*.mp3;*.wav\0");
        let title = wide("Musiqa tanlang");
        p.lStructSize = size_of::<OPENFILENAMEW>() as u32;
        p.hwndOwner = hw;
        p.lpstrTitle = title.as_ptr();
        p.lpstrFilter = filter.as_ptr();
        p.lpstrFile = buf.as_mut_ptr();
        p.nMaxFile = buf.len() as u32;
        p.Flags = OFN_NOCHANGEDIR | OFN_ALLOWMULTISELECT | OFN_EXPLORER | OFN_FILEMUSTEXIST;
        if GetOpenFileNameW(&mut p) == 0 {
            return true;
        }
        let mut paths = buf
            .split(|&u| u == 0)
            .take_while(|s| !s.is_empty())
            .map(decode);
        let Some(path) = paths.next() else {
            return true;
        };
        self.list = paths.map(|f| format!("{path}\\{f}")).collect();
        if self.list.is_empty() {
            self.list.push(path)
        }
        self.play(0, a)
    }
    unsafe fn play(&mut self, i: usize, a: &mut Audio) -> bool {
        send("close glassaudio");
        *a = Audio::default();
        self.index = i;
        let path = &self.list[i];
        if path.contains('"') {
            return false;
        }
        if send(&format!("open \"{path}\" alias glassaudio")).is_none()
            && send(&format!("open \"{path}\" type mpegvideo alias glassaudio")).is_none()
        {
            return false;
        }
        send("set glassaudio time format milliseconds");
        if send("play glassaudio").is_none() {
            send("close glassaudio");
            return false;
        }
        a.title = path.rsplit('\\').next().unwrap_or(path).to_string();
        a.playing = true;
        a.len = send("status glassaudio length")
            .and_then(|t| t.parse().ok())
            .unwrap_or(0);
        true
    }
    pub unsafe fn command(&mut self, id: i32, a: &mut Audio) -> bool {
        if id == 3 {
            self.list.clear();
            *a = Audio::default();
            send("close glassaudio");
            return true;
        }
        if a.title.is_empty() {
            let mut keys: [INPUT; 2] = zeroed();
            for k in &mut keys {
                k.r#type = INPUT_KEYBOARD;
                k.Anonymous.ki.wVk = match id {
                    -1 => VK_MEDIA_PREV_TRACK,
                    1 => VK_MEDIA_NEXT_TRACK,
                    _ => VK_MEDIA_PLAY_PAUSE,
                }
            }
            keys[1].Anonymous.ki.dwFlags = KEYEVENTF_KEYUP;
            return SendInput(2, keys.as_ptr(), size_of::<INPUT>() as i32) == 2;
        }
        if id == 0 {
            if a.playing {
                if send("pause glassaudio").is_some() {
                    a.playing = false
                }
            } else {
                if a.pos >= a.len.saturating_sub(80) {
                    send("seek glassaudio to start");
                }
                a.playing = send("play glassaudio").is_some()
            }
            return true;
        }
        let n = (self.index as i32 + id).rem_euclid(self.list.len() as i32);
        self.play(n as usize, a)
    }
    pub unsafe fn seek(&self, a: &mut Audio, f: i32) {
        let pos = a.len as u64 * f as u64 / 100;
        if send(&format!("seek glassaudio to {pos}")).is_some() {
            a.pos = pos as u32;
            if a.playing {
                a.playing = send("play glassaudio").is_some()
            }
        }
    }
    pub unsafe fn tick(&mut self, a: &mut Audio) {
        if !a.playing {
            return;
        }
        if let Some(p) = send("status glassaudio position").and_then(|s| s.parse().ok()) {
            a.pos = p
        }
        if send("status glassaudio mode").as_deref() == Some("stopped") {
            if self.index + 1 < self.list.len() {
                self.play(self.index + 1, a);
            } else {
                a.pos = a.len;
                a.playing = false;
            }
        }
    }
}
impl Drop for Player {
    fn drop(&mut self) {
        if !self.list.is_empty() {
            unsafe {
                send("close glassaudio");
            }
        }
    }
}
