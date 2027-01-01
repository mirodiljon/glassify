use crate::{glass::*, model::*};
use Act::*;
use Page::{Apps, Calendar, Center, Closed, Focus, Home, Music, Settings, Themes};
pub const LEFT: usize = 0;
pub const ISLAND: usize = 1;
pub const RIGHT: usize = 2;
pub const DOCK: usize = 3;
pub const SIDE: usize = 4;
pub const POP: usize = 5;
pub fn layout(m: &Model, id: usize, sw: i32, sh: i32, s: f32) -> Option<(i32, i32, i32, i32)> {
    let mode = m.p.mode;
    let (w, h) = match id {
        LEFT => (228, 44),
        ISLAND if mode != 3 && m.p.island => (246, 44),
        RIGHT if mode != 3 => (287, 44),
        DOCK if mode != 3 && m.p.dock => (
            246 + if mode == 2 {
                0
            } else {
                m.pins().len() as i32 * 56
            },
            74,
        ),
        SIDE if mode != 3 && m.p.widget && m.page == Closed => (252, 254),
        POP => match m.page {
            Closed => return None,
            Home => (960, 532),
            Settings => (750, 562),
            Themes => (666, 408),
            Center => (464, 486),
            Music => (454, 250),
            Focus => (462, 558),
            Apps => (778, 538),
            Page::City => (480, 502),
            Page::Power => (562, 205),
            Calendar => (400, 412),
            Page::Mode => (450, 382),
        },
        _ => return None,
    };
    let (wp, hp) = dims(w, h, s);
    let (cx, cy) = ((sw - wp) / 2, (sh - hp) / 2);
    let a = px(5, s);
    let top = px(55, s);
    let (x, y) = match id {
        LEFT => (a, 0),
        ISLAND => (cx, 0),
        RIGHT => (sw - wp - a, 0),
        DOCK => (cx, sh - hp - a),
        SIDE => (a, top),
        _ => match m.page {
            Calendar | Center => (sw - wp - a, top),
            Music => (cx, top),
            Focus => (a, top),
            Apps => (cx, sh - hp - px(82, s)),
            _ => (cx, cy - px(8, s)),
        },
    };
    Some((x.max(0), y.max(0), w, h))
}
pub fn draw(
    art: &mut Art,
    base: &mut Base,
    m: &Model,
    id: usize,
    screen: (i32, i32),
    s: f32,
    mo: Motion,
) -> Option<(i32, i32, Frame)> {
    let (x, y, w, h) = layout(m, id, screen.0, screen.1, s)?;
    let mut c = Canvas::start(art, base, &m.p, mo, (w, h), s, [x, y, screen.0, screen.1]);
    match id {
        LEFT => {
            c.icon(13, 9, 26, "logo", c.a);
            c.bold([47, 0, 83, 44], "Glassify", 16, W);
            c.hit([0, 0, 132, 44], Go(Home));
            c.fill([134, 12, 1, 20], 1, W, 70);
            c.icon(147, 13, 18, "timer", c.a);
            c.bold([172, 0, 51, 44], "Fokus", 13, W);
            c.hit([135, 0, 93, 44], Go(Focus))
        }
        ISLAND => {
            let clock = m.deadline.is_some() || m.left == 0 || m.p.mode == 1;
            let game = !clock && m.p.mode == 2;
            let text = if clock {
                format!("{}   {}", PERIOD[m.timer], counter(m.left))
            } else if game {
                format!("CPU {}    RAM {}", pct(m.stats.cpu), pct(m.stats.mem))
            } else if m.audio.title.is_empty() {
                "Musiqa".to_string()
            } else {
                m.audio.title.clone()
            };
            c.icon(
                15,
                12,
                20,
                if clock {
                    "timer"
                } else if game {
                    "activity"
                } else {
                    "audio-lines"
                },
                c.a,
            );
            c.bold([45, 0, 150, 44], &text, 13, W);
            c.hit(
                [0, 0, 198, 44],
                Go(if clock {
                    Focus
                } else if game {
                    Home
                } else {
                    Music
                }),
            );
            c.button(
                [204, 5, 36, 34],
                if clock {
                    Start
                } else if game {
                    Go(Page::Mode)
                } else {
                    Media(0)
                },
                if game {
                    "gamepad-2"
                } else if (clock && m.deadline.is_some()) || (!clock && m.audio.playing) {
                    "pause"
                } else {
                    "play"
                },
                "",
                true,
            )
        }
        RIGHT => {
            c.icon(15, 12, 20, MODES[m.p.mode].1, c.a);
            c.hit([0, 0, 45, 44], Go(Page::Mode));
            c.icon(
                53,
                13,
                18,
                if m.stats.mute { "volume-x" } else { "volume-2" },
                W,
            );
            c.icon(85, 13, 18, "sliders-horizontal", W);
            c.hit([45, 0, 70, 44], Go(Center));
            c.fill([115, 12, 1, 20], 1, W, 64);
            c.mid([121, 0, 91, 44], &m.now.date(), 12, SUB);
            c.mid([210, 0, 68, 44], &m.now.time(), 15, W);
            c.hit([115, 0, 172, 44], Go(Calendar))
        }
        DOCK => {
            c.button([12, 14, 46, 46], Go(Apps), "layout-grid", "", true);
            c.button([65, 14, 46, 46], Go(Focus), "list-checks", "", false);
            c.fill([121, 18, 1, 38], 1, W, 66);
            let mut left = 126;
            if m.p.mode != 2 {
                for i in m.pins() {
                    let z = c.mo.heat(Run(i));
                    let k = (42. + z * 10.) as i32;
                    app_icon(
                        &mut c,
                        m,
                        i,
                        left + (56 - k) / 2,
                        (74 - k) / 2 - (5. * z) as i32,
                        k,
                    );
                    c.hit([left, 2, 56, 70], Run(i));
                    left += 56;
                }
            }
            c.button(
                [left + 3, 14, 46, 46],
                Go(Home),
                "layout-dashboard",
                "",
                false,
            );
            c.button([left + 56, 14, 46, 46], Go(Settings), "settings", "", false);
        }
        SIDE => {
            c.bold([19, 10, 160, 27], &m.now.date(), 14, c.a);
            c.bold([17, 28, 181, 58], &m.now.time(), 39, W);
            c.hit([10, 10, 180, 70], Go(Calendar));
            c.button([201, 16, 36, 36], Toggle(2), "x", "", false);
            stats(&mut c, m, 10, 92, 232)
        }
        _ => {
            match m.page {
                Home => home(&mut c, m),
                Settings => settings(&mut c, m),
                Themes => themes(&mut c, m),
                Apps => apps(&mut c, m),
                Focus => focus(&mut c, m),
                Calendar => calendar(&mut c, m),
                Music => {
                    head(&mut c, "music-2", "Musiqa");
                    player(&mut c, m, 17, 69, 420)
                }
                Center => center(&mut c, m),
                _ => extras(&mut c, m),
            }
            if !m.note.is_empty() {
                let q = (w - 24).min(462);
                c.fill([(w - q) / 2, h - 54, q, 41], 18, c.a, 255);
                c.mid([(w - q) / 2 + 6, h - 54, q - 12, 41], &m.note, 13, INK)
            }
        }
    }
    Some((x, y, c.f))
}
fn head(c: &mut Canvas, g: &'static str, title: &str) {
    c.icon(23, 22, 23, g, c.a);
    c.bold([57, 10, c.w - 179, 48], title, 20, W);
    c.button(
        [c.w - 102, 16, 37, 36],
        Go(Home),
        "layout-dashboard",
        "",
        false,
    );
    c.button([c.w - 57, 16, 37, 36], Go(Closed), "x", "", false)
}
fn pct(v: Option<u32>) -> String {
    v.map(|n| format!("{n}%")).unwrap_or("—".into())
}
fn app_icon(c: &mut Canvas, m: &Model, i: usize, x: i32, y: i32, s: i32) {
    if i >= BUILT.len() && c.app_image([x, y, s, s], &m.apps[i].key) {
        return;
    }
    let color = if i < BUILT.len() {
        BUILT[i].3
    } else {
        THEMES[i % 7].1
    };
    c.lens([x, y, s, s], s / 3, color, 222);
    if i < BUILT.len() {
        let k = s * 59 / 100;
        c.icon(x + (s - k) / 2, y + (s - k) / 2, k, BUILT[i].2, INK)
    } else {
        let initials = m.apps[i]
            .label
            .chars()
            .take(2)
            .collect::<String>()
            .to_uppercase();
        c.mid([x + 1, y, s - 2, s], &initials, s * 38 / 100, INK)
    }
}
fn stats(c: &mut Canvas, m: &Model, x: i32, y: i32, w: i32) {
    c.pane([x, y, w, 151], 22);
    c.bold([x + 18, y + 12, w - 74, 25], "Tizim", 15, W);
    c.icon(x + w - 40, y + 15, 19, "activity", c.a);
    for (k, (g, title, val, color)) in [
        ("cpu", "CPU", m.stats.cpu, c.a),
        ("memory-stick", "RAM", m.stats.mem, 0xd3beff),
        ("hard-drive", "Disk", m.stats.disk, ROSE),
    ]
    .into_iter()
    .enumerate()
    {
        let dy = y + 52 + k as i32 * 32;
        c.icon(x + 17, dy, 17, g, color);
        c.bold([x + 41, dy - 4, 42, 24], title, 12, SUB);
        c.bar(
            [x + 85, dy + 6, w - 155, 6],
            val.unwrap_or(0) as i32,
            color,
            Idle,
        );
        c.text([x + w - 64, dy - 4, 47, 24], &pct(val), 13, W, true, 2)
    }
    c.hit([x, y, w, 151], Run(8))
}
fn volume(c: &mut Canvas, m: &Model, x: i32, y: i32, w: i32, light: bool) {
    let val = if light { m.stats.light } else { m.stats.volume };
    c.pane([x, y, w, 58], 22);
    let g = if light {
        "sun"
    } else if m.stats.mute {
        "volume-x"
    } else {
        "volume-2"
    };
    c.button(
        [x + 10, y + 10, 38, 38],
        if light { Link("display") } else { Mute },
        g,
        "",
        !light && m.stats.mute,
    );
    if let Some(v) = val {
        c.bar(
            [x + 64, y + 26, w - 139, 6],
            v as i32,
            if light {
                SUN
            } else if m.stats.mute {
                SUB
            } else {
                c.a
            },
            if light { Light } else { Volume },
        );
        c.text([x + w - 60, y + 12, 44, 34], &pct(val), 13, W, true, 2)
    } else {
        c.button(
            [x + 57, y + 10, w - 68, 38],
            Link(if light { "display" } else { "sound" }),
            "",
            if light {
                "Ekran sozlamalari"
            } else {
                "Ovoz sozlamalari"
            },
            false,
        )
    }
}
fn player(c: &mut Canvas, m: &Model, x: i32, y: i32, w: i32) {
    c.pane([x, y, w, 164], 24);
    c.picture([x + 14, y + 15, 81, 81], m.p.theme, 19);
    c.fill([x + 30, y + 31, 49, 49], 25, 0x0a0d22, 132);
    c.icon(x + 41, y + 42, 26, "music-2", W);
    let local = !m.audio.title.is_empty();
    c.bold(
        [x + 111, y + 13, w - 173, 29],
        if local { &m.audio.title } else { "Musiqa" },
        16,
        W,
    );
    let t = if local {
        format!(
            "{}   /   {}",
            counter(m.audio.pos / 1000),
            counter(m.audio.len / 1000)
        )
    } else {
        "Windows pleyeri".into()
    };
    c.label([x + 111, y + 39, w - 170, 23], &t, 12, SUB);
    c.button(
        [x + w - 53, y + 16, 38, 38],
        Media(2),
        "folder-open",
        "",
        false,
    );
    let a = w - 130;
    for i in 0..a / 4 {
        let t = i as f32;
        let h = 4 + ((0.26 * t).sin().abs() * (t * 0.117).cos().abs() * 19.) as i32;
        let progress =
            local && (i * 4) as f64 / (a as f64) < m.audio.pos as f64 / m.audio.len.max(1) as f64;
        c.fill(
            [x + 111 + i * 4, y + 80 - h / 2, 2, h],
            1,
            if progress { c.a } else { W },
            if progress { 250 } else { 110 },
        )
    }
    if local {
        c.hit([x + 111, y + 65, a, 31], Seek)
    }
    c.button(
        [x + 15, y + 111, 39, 38],
        Go(Center),
        "headphones",
        "",
        false,
    );
    c.button(
        [x + w / 2 - 79, y + 111, 40, 38],
        Media(-1),
        "skip-back",
        "",
        false,
    );
    c.button(
        [x + w / 2 - 23, y + 107, 46, 46],
        Media(0),
        if m.audio.playing { "pause" } else { "play" },
        "",
        true,
    );
    c.button(
        [x + w / 2 + 39, y + 111, 40, 38],
        Media(1),
        "skip-forward",
        "",
        false,
    );
    c.button(
        [x + w - 54, y + 111, 39, 38],
        Media(if local { 3 } else { 2 }),
        if local { "x" } else { "list-music" },
        "",
        false,
    )
}
fn weather(c: &mut Canvas, m: &Model, x: i32, y: i32, w: i32) {
    c.pane([x, y, w, 86], 23);
    let mut title = "Ob-havo".into();
    let mut sub = "Shaharni tanlang".to_string();
    let mut icon = "cloud-sun";
    if let Some(city) = m.p.city {
        title = CITIES[city].0.to_string();
        if let Some((temp, code)) = m.weather {
            title = format!("{temp}°C   {title}");
            let (g, t) = match code {
                0 => ("sun", "Ochiq"),
                1 | 2 => ("cloud-sun", "Kam bulutli"),
                3 => ("cloud", "Bulutli"),
                45 | 48 => ("cloud-fog", "Tuman"),
                71..=77 | 85 | 86 => ("cloud-snow", "Qor"),
                95.. => ("cloud-lightning", "Momaqaldiroq"),
                _ => ("cloud-rain", "Yomg‘ir"),
            };
            icon = g;
            sub = format!("{t}   ·   Open-Meteo")
        } else {
            sub = if m.fetching {
                "Yuklanmoqda…"
            } else {
                "Yangilash uchun bosing"
            }
            .into()
        }
    }
    c.lens([x + 15, y + 14, 58, 58], 21, c.a, 43);
    c.icon(x + 26, y + 24, 36, icon, c.a);
    c.bold([x + 88, y + 12, w - 132, 31], &title, 19, W);
    c.label([x + 88, y + 44, w - 119, 24], &sub, 13, SUB);
    c.icon(x + w - 36, y + 34, 18, "chevron-right", SUB);
    c.hit([x, y, w, 86], Go(Page::City))
}
fn quick(c: &mut Canvas, x: i32, y: i32, w: i32, full: bool) {
    let cols = if full { 3 } else { 2 };
    let cw = (w - 30 - (cols - 1) * 8) / cols;
    c.pane([x, y, w, if full { 208 } else { 222 }], 23);
    c.bold([x + 17, y + 9, w - 66, 32], "Tezkor boshqaruv", 15, W);
    for (i, (id, g, t, color)) in [
        (Link("wifi"), "wifi", "Wi-Fi", c.a),
        (Link("bt"), "bluetooth", "Bluetooth", 0xb9d4ff),
        (Link("display"), "sun", "Yorqinlik", SUN),
        (Run(5), "scissors", "Skrinshot", ROSE),
        (Link("sound"), "headphones", "Audio", MINT),
        (Run(4), "monitor-cog", "Windows", 0xd6c7ff),
        (Link("hotspot"), "wifi", "Hotspot", c.a),
        (Power(0), "lock-keyhole", "Qulflash", c.a),
        (Go(Page::Power), "power", "Quvvat", ROSE),
    ]
    .into_iter()
    .enumerate()
    .take(if full { 9 } else { 6 })
    {
        let i = i as i32;
        let dx = x + 15 + i % cols * (cw + 8);
        let bh = if full { 43 } else { 47 };
        let dy = y + 46 + i / cols * (bh + 7);
        let b = [dx, dy, cw, bh];
        c.lens(b, 15, W, 15 + (c.mo.heat(id) * 27.) as u32);
        c.icon(dx + 10, dy + bh / 2 - 9, 18, g, color);
        c.bold([dx + 35, dy, cw - 38, bh], t, 12, W);
        c.hit(b, id);
    }
}
fn home(c: &mut Canvas, m: &Model) {
    c.pane([16, 16, 195, 500], 25);
    c.lens([80, 36, 67, 67], 24, c.a, 192);
    c.icon(91, 47, 45, "logo", INK);
    c.mid([23, 109, 181, 29], &m.user, 16, W);
    c.mid([28, 138, 171, 22], "Glassify   /   2.0", 12, SUB);
    c.fill([34, 173, 159, 1], 1, W, 48);
    let mode = MODES[m.p.mode];
    for (i, (p, g, label)) in [
        (Apps, "layout-grid", "Ilovalar"),
        (Focus, "timer", "Fokus"),
        (Page::Mode, mode.1, mode.0),
        (Themes, "palette", "Mavzular"),
        (Settings, "settings", "Sozlamalar"),
    ]
    .into_iter()
    .enumerate()
    {
        c.button([28, 190 + i as i32 * 51, 171, 43], Go(p), g, label, i == 0)
    }
    c.button([28, 458, 49, 44], Act::Power(0), "lock-keyhole", "", false);
    c.button([89, 458, 49, 44], Go(Page::Power), "power", "", false);
    c.button([150, 458, 49, 44], Go(Closed), "x", "", false);
    let x = 223;
    let w = 410;
    c.pane([x, 16, w, 111], 23);
    c.lens([x + 14, 31, 79, 81], 21, c.a, 215);
    c.mid([x + 14, 29, 79, 81], &format!("{:02}", m.now.h), 43, INK);
    for dy in [62, 79] {
        c.fill([x + 98, dy, 5, 5], 3, W, 232)
    }
    c.lens([x + 109, 31, 79, 81], 21, W, 28);
    c.mid([x + 109, 29, 79, 81], &format!("{:02}", m.now.min), 43, W);
    c.icon(x + 208, 41, 17, "calendar-days", c.a);
    c.bold([x + 233, 37, 164, 25], WEEK[m.now.wd], 14, c.a);
    c.bold([x + 208, 63, 195, 40], &m.now.date(), 23, W);
    c.hit([x, 16, w, 111], Go(Calendar));
    weather(c, m, x, 139, w);
    player(c, m, x, 237, w);
    c.pane([x, 413, w, 103], 23);
    c.icon(x + 18, 432, 20, "list-checks", c.a);
    c.bold([x + 46, 427, 190, 31], "Vazifalar", 16, W);
    let t =
        m.p.tasks
            .iter()
            .find(|t| !t.1)
            .map(|t| t.0.as_str())
            .unwrap_or("Yangi vazifa qo‘shish");
    c.label([x + 18, 465, 242, 31], t, 14, SUB);
    c.lens([x + 275, 429, 119, 71], 19, c.a, 24);
    c.mid([x + 275, 434, 119, 24], PERIOD[m.timer], 12, c.a);
    c.mid([x + 275, 453, 119, 40], &counter(m.left), 23, W);
    c.hit([x, 413, w, 103], Go(Focus));
    quick(c, 645, 16, 299, false);
    volume(c, m, 645, 250, 299, false);
    stats(c, m, 645, 320, 299);
    c.icon(
        651,
        487,
        18,
        if m.stats.battery.is_some() {
            "battery-medium"
        } else {
            "plug"
        },
        SUB,
    );
    c.label(
        [678, 478, 130, 36],
        &m.stats
            .battery
            .map(|v| format!("{v}%"))
            .unwrap_or("Elektr tarmog‘i".into()),
        12,
        SUB,
    );
    c.text([797, 478, 139, 36], "Boshqaruv   ›", 14, c.a, true, 2);
    c.hit([797, 478, 139, 36], Go(Center));
}
fn center(c: &mut Canvas, m: &Model) {
    head(c, "sliders-horizontal", "Boshqaruv");
    quick(c, 17, 68, 430, true);
    volume(c, m, 17, 287, 430, false);
    volume(c, m, 17, 356, 430, true);
    c.button(
        [18, 425, 208, 44],
        Go(Settings),
        "settings",
        "Sozlamalar",
        false,
    );
    c.button(
        [237, 425, 209, 44],
        Go(Page::Mode),
        "panels-top-left",
        "Rejimlar",
        false,
    );
}
fn settings(c: &mut Canvas, m: &Model) {
    head(c, "settings-2", "Glassify sozlamalari");
    c.pane([17, 68, 353, 417], 25);
    c.pane([381, 68, 352, 417], 25);
    c.icon(36, 88, 20, "swatch-book", c.a);
    c.bold([65, 81, 285, 34], "Ko‘rinish va harakat", 16, W);
    c.label([36, 132, 200, 24], "Shaffoflik", 14, W);
    c.text(
        [251, 132, 99, 24],
        &format!("{}%", m.p.glass),
        14,
        c.a,
        true,
        2,
    );
    c.bar([44, 174, 298, 6], m.p.glass, c.a, Glass);
    for (row, (title, names, chosen)) in [
        ("Fon xiraligi", vec!["Yengil", "O‘rta", "Kuchli"], m.p.blur),
        (
            "Animatsiya",
            vec!["O‘chiq", "Tez", "Ravon", "Sekin"],
            m.p.speed,
        ),
        ("Panel o‘lchami", vec!["Kichik", "O‘rta", "Katta"], m.p.size),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 207 + row as i32 * 89;
        c.label([36, y, 291, 25], title, 14, W);
        let step = 322 / names.len() as i32;
        for (i, l) in names.iter().enumerate() {
            c.button(
                [35 + step * i as i32, y + 32, step - 6, 38],
                match row {
                    0 => Blur(i),
                    1 => Speed(i),
                    _ => Size(i),
                },
                "",
                l,
                chosen == i,
            )
        }
    }
    c.icon(400, 88, 20, "panels-top-left", c.a);
    c.bold([430, 81, 281, 34], "Ish stoli", 16, W);
    for (i, (name, checked)) in [
        ("Windows bilan ishga tushish", m.p.startup),
        ("Doim yuqorida", m.p.top),
        ("Yon vidjet", m.p.widget),
        ("Pastki panel", m.p.dock),
        ("Musiqa paneli", m.p.island),
        ("Ish stoli fonidan foydalanish", m.p.system_bg),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 123 + i as i32 * 48;
        let a = Toggle(i);
        c.label([401, y, 252, 43], name, 14, W);
        let mut v = if checked { 1. } else { 0. };
        if c.mo.toggle == Some(i) {
            v = if checked { c.mo.phase } else { 1. - c.mo.phase }
        }
        c.lens(
            [663, y + 8, 49, 27],
            14,
            if checked { c.a } else { W },
            if checked { 212 } else { 25 } + (c.mo.heat(a) * 14.) as u32,
        );
        c.fill(
            [667 + (v * 22.) as i32, y + 12, 19, 19],
            10,
            if checked { INK } else { W },
            255,
        );
        c.hit([393, y, 327, 43], a);
    }
    c.fill([401, 415, 310, 1], 1, W, 38);
    c.label([400, 424, 148, 48], "Fokus vaqti", 14, W);
    c.button([548, 431, 34, 34], FocusLen(-5), "minus", "", false);
    c.mid([586, 431, 87, 34], &format!("{} daq", m.p.focus), 13, W);
    c.button([677, 431, 34, 34], FocusLen(5), "plus", "", false);
    c.button([19, 497, 212, 46], Go(Themes), "palette", "Mavzular", true);
    c.button(
        [240, 497, 212, 46],
        Go(Page::Mode),
        "panels-top-left",
        "Rejimlar",
        false,
    );
    c.button(
        [503, 497, 227, 46],
        Quit,
        "circle-power",
        "Glassifydan chiqish",
        false,
    );
}
fn themes(c: &mut Canvas, m: &Model) {
    head(c, "palette", "Mavzular");
    for (i, t) in THEMES.iter().enumerate() {
        let x = 19 + i as i32 % 4 * 158;
        let y = 71 + i as i32 / 4 * 125;
        let active = m.p.theme == i;
        let b = [x, y, 151, 117];
        c.lens(
            b,
            20,
            if active { c.a } else { W },
            if active { 216 } else { 22 },
        );
        c.picture([x + 6, y + 6, 139, 76], i, 16);
        c.mid(
            [x + 2, y + 82, 147, 33],
            t.0,
            13,
            if active { INK } else { W },
        );
        c.hit(b, Theme(i))
    }
    c.button(
        [493, 198, 151, 51],
        Link("walls"),
        "images",
        "Fonlar",
        false,
    );
    c.button(
        [493, 258, 151, 51],
        Link("personal"),
        "image",
        "Windows",
        false,
    );
    c.label(
        [22, 323, 625, 27],
        "Mavzu panel rangini o‘zgartiradi. Fon rasmini “Fonlar” papkasidan tanlang.",
        13,
        SUB,
    );
    c.button(
        [19, 354, 205, 37],
        Go(Settings),
        "settings",
        "Sozlamalar",
        false,
    );
}
fn input(c: &mut Canvas, b: Box4, s: &str, empty: &str, g: &'static str) {
    let [x, y, w, h] = b;
    c.lens(b, 17, 0x091931, 129);
    c.icon(x + 16, y + h / 2 - 10, 20, g, c.a);
    let tail = s
        .chars()
        .rev()
        .take(((w - 90) / 10) as usize)
        .collect::<String>()
        .chars()
        .rev()
        .collect::<String>();
    c.label(
        [x + 48, y, w - 92, h],
        if s.is_empty() { empty } else { &tail },
        14,
        if s.is_empty() { SUB } else { W },
    );
    c.hit(b, Input);
    if !s.is_empty() {
        c.button([x + w - 40, y + 8, 32, 32], Clear, "x", "", false)
    }
}
fn apps(c: &mut Canvas, m: &Model) {
    head(c, "layout-grid", "Ilovalar");
    input(
        c,
        [21, 67, 736, 48],
        &m.query,
        "Ilova yoki fayl nomini yozing, yoki hisoblang  ·  25 × 4",
        "search",
    );
    let list = m.matches();
    if list.is_empty() {
        c.icon(367, 210, 44, "search", c.a);
        c.mid(
            [42, 276, 694, 52],
            &calc(&m.query).unwrap_or("Ilova topilmadi".into()),
            22,
            W,
        )
    }
    let pins = m.pins();
    let mut hint = None;
    for (k, &i) in list.iter().skip(m.scroll).take(24).enumerate() {
        let x = 21 + k as i32 % 6 * 124;
        let y = 128 + k as i32 / 6 * 83;
        let b = [x, y, 117, 79];
        let active = m.selection == m.scroll + k;
        let over = c.mo.heat(Run(i));
        if c.mo.to == Run(i) {
            hint = Some(m.apps[i].label.as_str());
        }
        if active || over > 0. {
            c.lens(b, 18, c.a, if active { 56 } else { (over * 36.) as u32 })
        }
        app_icon(c, m, i, x + 38, y + 7 - (over * 3.) as i32, 40);
        c.mid([x + 4, y + 50, 109, 24], &m.apps[i].label, 12, W);
        if pins.contains(&i) {
            c.icon(x + 89, y + 10, 14, "pin", c.a)
        }
        c.hit(b, Run(i))
    }
    c.fill([23, 466, 729, 1], 1, W, 41);
    if m.query.is_empty() {
        c.label(
            [24, 479, 465, 38],
            hint.unwrap_or(if m.scanning {
                "Ilovalar topilmoqda…"
            } else {
                "O‘ng tugma bilan ilovani pastki panelga qo‘shing yoki olib tashlang."
            }),
            13,
            SUB,
        )
    } else {
        c.button(
            [22, 480, 222, 38],
            SearchFiles,
            "files",
            "Fayllardan qidirish",
            false,
        )
    }
    c.button([501, 480, 40, 38], Scan, "refresh-cw", "", false);
    c.button([568, 480, 40, 38], Scroll(-24), "chevron-left", "", false);
    c.mid(
        [609, 480, 104, 38],
        &format!(
            "{} / {}",
            if list.is_empty() {
                0
            } else {
                m.scroll / 24 + 1
            },
            list.len().div_ceil(24)
        ),
        14,
        W,
    );
    c.button([716, 480, 40, 38], Scroll(24), "chevron-right", "", false)
}
fn focus(c: &mut Canvas, m: &Model) {
    head(c, "list-checks", "Vazifalar");
    for (i, name) in ["Hammasi", "Faol", "Bajarilgan"].iter().enumerate() {
        c.button(
            [19 + i as i32 * 143, 68, 137, 36],
            Filter(i),
            "",
            name,
            m.filter == i,
        )
    }
    input(
        c,
        [19, 116, 365, 48],
        &m.draft,
        "Vazifani yozing…",
        "square-pen",
    );
    c.button([395, 116, 48, 48], Add, "plus", "", true);
    let tasks = m.tasks();
    if tasks.is_empty() {
        c.icon(211, 237, 40, "list-todo", c.a);
        c.mid([33, 286, 396, 33], "Ro‘yxat bo‘sh", 15, SUB)
    }
    for (k, &i) in tasks.iter().skip(m.scroll).take(5).enumerate() {
        let y = 175 + k as i32 * 41;
        let t = &m.p.tasks[i];
        c.pane([19, y, 424, 37], 14);
        c.icon(
            31,
            y + 9,
            19,
            if t.1 { "circle-check" } else { "circle" },
            if t.1 { MINT } else { SUB },
        );
        c.label([60, y, 332, 37], &t.0, 14, if t.1 { SUB } else { W });
        c.hit([19, y, 378, 37], Task(i));
        c.button([404, y + 3, 33, 31], Remove(i), "trash-2", "", false)
    }
    c.label(
        [26, 382, 278, 32],
        &format!(
            "{} ta faol  /  {} ta jami",
            m.p.tasks.iter().filter(|t| !t.1).count(),
            m.p.tasks.len()
        ),
        13,
        SUB,
    );
    c.button([366, 382, 35, 32], Scroll(-1), "chevron-left", "", false);
    c.button([408, 382, 35, 32], Scroll(1), "chevron-right", "", false);
    c.pane([19, 424, 424, 117], 22);
    for (i, t) in PERIOD.iter().enumerate() {
        c.button(
            [30 + i as i32 * 136, 435, 130, 32],
            Clock(i),
            "",
            t,
            m.timer == i,
        )
    }
    c.bold([36, 469, 171, 60], &counter(m.left), 35, W);
    if m.left == 0 {
        c.bold([177, 480, 140, 37], "Vaqt tugadi", 13, c.a)
    }
    c.button([330, 477, 44, 44], Reset, "rotate-ccw", "", false);
    c.button(
        [383, 477, 44, 44],
        Start,
        if m.deadline.is_some() {
            "pause"
        } else {
            "play"
        },
        "",
        true,
    );
}
fn calendar(c: &mut Canvas, m: &Model) {
    head(c, "calendar-days", "Taqvim");
    let (y, mon, wd, days) = m.now.calendar(m.month);
    c.button([20, 69, 38, 36], Scroll(-1), "chevron-left", "", false);
    c.button([342, 69, 38, 36], Scroll(1), "chevron-right", "", false);
    c.mid(
        [63, 66, 274, 40],
        &format!("{}   {y}", MONTH[mon as usize - 1]),
        18,
        W,
    );
    c.hit([63, 66, 274, 40], Today);
    for (i, t) in ["Du", "Se", "Ch", "Pa", "Ju", "Sh", "Ya"]
        .iter()
        .enumerate()
    {
        c.mid([23 + i as i32 * 51, 115, 47, 29], t, 13, c.a)
    }
    for day in 1..=days {
        let k = day - 1 + wd;
        let x = 23 + k % 7 * 51;
        let y = 152 + k / 7 * 40;
        let active = m.month == 0 && day == m.now.d;
        if active {
            c.fill([x + 6, y, 35, 35], 17, c.a, 255)
        }
        c.text(
            [x, y, 47, 35],
            &day.to_string(),
            15,
            if active { INK } else { W },
            active,
            1,
        )
    }
}
fn extras(c: &mut Canvas, m: &Model) {
    match m.page {
        Page::City => {
            head(c, "cloud-sun", "Ob-havo");
            for (i, city) in CITIES.iter().enumerate() {
                c.button(
                    [18 + (i as i32 % 2) * 226, 70 + (i as i32 / 2) * 44, 218, 38],
                    Act::City(Some(i)),
                    "map-pin",
                    city.0,
                    m.p.city == Some(i),
                )
            }
            c.button(
                [18, 383, 218, 41],
                Act::City(None),
                "cloud-off",
                "O‘chirish",
                false,
            );
            c.button(
                [244, 383, 218, 41],
                Link("weather"),
                "external-link",
                "Open-Meteo",
                false,
            );
            c.mid(
                [18, 431, 444, 24],
                "Ob-havo uchun tanlangan shahar koordinatalari",
                13,
                SUB,
            );
            c.mid(
                [18, 454, 444, 24],
                "Open-Meteo xizmatiga yuboriladi.",
                13,
                SUB,
            )
        }
        Page::Mode => {
            head(c, "panels-top-left", "Rejimlar");
            for (i, t) in MODES.iter().enumerate() {
                let y = 70 + i as i32 * 73;
                let b = [18, y, 414, 65];
                let active = m.p.mode == i;
                c.lens(b, 18, c.a, if active { 59 } else { 12 });
                c.icon(36, y + 21, 23, t.1, c.a);
                c.bold([73, y + 6, 308, 25], t.0, 16, W);
                c.label(
                    [73, y + 32, 318, 24],
                    [
                        "Yuqori va pastki panellar",
                        "Taymer va vazifalar",
                        "CPU va RAM, ixcham panel",
                        "Faqat yuqori chap tugma",
                    ][i],
                    13,
                    SUB,
                );
                if active {
                    c.icon(390, y + 21, 22, "check", c.a)
                }
                c.hit(b, Act::Mode(i))
            }
        }
        Page::Power => {
            head(c, "circle-power", "Quvvat");
            for (i, (g, t)) in [
                ("lock-keyhole", "Qulf"),
                ("log-out", "Chiqish"),
                ("moon", "Uyqu"),
                ("rotate-cw", "Qayta yuklash"),
                ("power", "O‘chirish"),
            ]
            .into_iter()
            .enumerate()
            {
                let x = 18 + i as i32 * 106;
                let b = [x, 70, 101, 91];
                c.lens(b, 20, W, 21);
                c.icon(x + 38, 86, 25, g, if i == 4 { ROSE } else { c.a });
                c.mid([x + 2, 117, 97, 32], t, 12, W);
                c.hit(b, Act::Power(i))
            }
            c.mid(
                [15, 163, 532, 34],
                "Har bir amal alohida tasdiqlanadi",
                12,
                SUB,
            )
        }
        _ => {}
    }
}
