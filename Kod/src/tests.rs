use crate::{glass::*, model::*, ui::*};
fn model() -> Model {
    let mut m = Model::new(Prefs::default());
    m.now = Clock {
        y: 2027,
        m: 1,
        d: 1,
        wd: 5,
        h: 10,
        min: 30,
    };
    m
}
#[test]
fn prefs_migration() {
    let p = Prefs::migrate("OQIM1 0 2 3 1 0\nP@notes\nNRobotni tekshirish\nYChizma\n");
    assert_eq!(p.theme, 1);
    assert!(p.widget);
    assert_eq!(p.city, Some(3));
    assert_eq!(p.tasks.len(), 2);
    assert!(p.tasks[1].1);
    assert_eq!(p.pins, [" @notes".trim()]);
    assert!(p.startup);
}
#[test]
fn settings_roundtrip() {
    let mut m = model();
    for i in 0..6 {
        m.change(Act::Toggle(i), 0)
    }
    m.change(Act::Blur(2), 0);
    m.change(Act::Theme(5), 0);
    m.change(Act::Speed(0), 0);
    m.change(Act::Size(0), 0);
    m.p.glass = 32;
    let path = std::env::temp_dir().join(format!("glassify-{}-prefs.json", std::process::id()));
    m.p.save(&path).unwrap();
    m.p.focus = 45;
    m.p.save(&path).unwrap();
    let (p, first) = Prefs::load(&path);
    std::fs::remove_file(path).unwrap();
    assert_eq!(m.p, p);
    assert!(!first);
    assert!(!p.startup);
    assert_eq!(p.motion(), 0);
}
#[test]
fn preferences_bounds() {
    let mut p = Prefs {
        speed: 70,
        theme: 31,
        mode: 86,
        city: Some(150),
        size: 312,
        blur: 5,
        glass: -10,
        focus: 9000,
        ..Default::default()
    };
    p.tidy();
    assert_eq!(p.city, None);
    assert_eq!(p.focus, 90);
    assert_eq!(p.glass, 0);
    assert_eq!(p.motion(), 360);
}
#[test]
fn login_command() {
    assert_eq!(
        login_value(r"C:\My tools\Ўзбек\Glassify.exe").unwrap(),
        "\"C:\\My tools\\Ўзбек\\Glassify.exe\" --login"
    );
    assert!(login_value(&"x".repeat(260)).is_none());
    assert!(login_value("abc\"xx").is_none());
}
#[test]
fn focus_sequence() {
    let mut m = model();
    m.change(Act::Start, 100);
    m.tick(2100);
    assert_eq!(m.left, 1498);
    m.change(Act::Start, 2200);
    assert!(m.deadline.is_none());
    m.tick(5200);
    assert_eq!(m.left, 1498);
    m.change(Act::Start, 6000);
    let end = m.deadline.unwrap();
    assert!(!m.tick(end - 1));
    assert!(m.tick(end));
    assert!(!m.tick(end + 1));
    m.change(Act::FocusLen(5), end);
    assert_eq!(m.left, 1800);
    for (i, d) in [(0, 1800), (1, 300), (2, 900)] {
        m.change(Act::Clock(i), 0);
        assert_eq!(m.left, d)
    }
}
#[test]
fn typing_in_uzbek() {
    let mut m = model();
    m.open(Page::Focus);
    m.input("O‘simlikni tekshir🪴\u{8}");
    m.change(Act::Add, 0);
    assert_eq!(m.p.tasks[0].0, "O‘simlikni tekshir");
    m.change(Act::Filter(1), 0);
    assert_eq!(m.tasks(), [0]);
    m.change(Act::Task(0), 0);
    assert!(m.tasks().is_empty());
    m.change(Act::Remove(0), 0);
    assert!(m.p.tasks.is_empty())
}
#[test]
fn search_and_pin() {
    let mut m = model();
    m.open(Page::Apps);
    m.input("KALKu");
    assert_eq!(m.matches(), [3]);
    m.change(Act::Clear, 0);
    for i in 0..40 {
        m.apps.push(Item::new(&format!("@{i}"), "Sinov"))
    }
    m.change(Act::Scroll(24), 0);
    assert_eq!(m.scroll, 24);
    for i in 4..13 {
        m.change(Act::Pin(i), 0)
    }
    assert_eq!(m.pins().len(), 8);
    m.change(Act::Pin(1), 0);
    assert_eq!(m.pins().len(), 7);
}
#[test]
fn calendar_check() {
    let m = model();
    assert_eq!(m.now.calendar(0), (2027, 1, 4, 31));
    assert_eq!(m.now.calendar(-35), (2024, 2, 3, 29));
    assert_eq!(m.now.calendar(-1), (2026, 12, 1, 31));
}
#[test]
fn arithmetic() {
    assert_eq!(calc("3,5 × 2").as_deref(), Some("= 7"));
    assert_eq!(calc("-15+4").unwrap(), "= -11");
    assert_eq!(calc("1 / 0").unwrap(), "Nolga bo‘lib bo‘lmaydi");
    assert!(calc("App").is_none());
}
#[test]
fn smooth_curves() {
    assert_eq!(ease(0.), 0.);
    assert_eq!(ease(1.), 1.);
    let mut last = 0.;
    for i in 1..=500 {
        let val = ease(i as f32 / 500.);
        assert!(val >= last && val <= 1.);
        last = val
    }
}
#[test]
fn render_all_panels() {
    let mut art = Art::new();
    let mut base = Base::default();
    let mut m = model();
    let mut count = 0;
    let mut hits = 0;
    m.p.widget = true;
    m.p.tasks = vec![("Vazifa".to_owned(), false); 8];
    m.stats.volume = Some(100);
    m.stats.light = Some(0);
    m.audio.len = 9000;
    m.audio.title = "Musiqa".into();
    m.user = "A".repeat(240);
    for (theme, (w, h, s)) in [
        (1024, 700, 0.82),
        (1280, 680, 0.90),
        (1366, 720, 1.),
        (1440, 852, 1.15),
        (1920, 1032, 1.25),
        (2560, 1392, 1.5),
        (3840, 2080, 2.),
    ]
    .into_iter()
    .enumerate()
    {
        m.p.theme = theme;
        m.p.blur = theme % 3;
        m.p.glass = (theme * 100 / 6) as i32;
        for pg in [
            Page::Home,
            Page::Settings,
            Page::City,
            Page::Calendar,
            Page::Focus,
            Page::Center,
            Page::Themes,
            Page::Apps,
            Page::Power,
            Page::Mode,
            Page::Music,
            Page::Closed,
        ] {
            m.open(pg);
            if pg == Page::Apps {
                m.input("a")
            }
            let ids = if pg == Page::Closed { 0..5 } else { 5..6 };
            for id in ids {
                let (x, y, f) = draw(
                    &mut art,
                    &mut base,
                    &m,
                    id,
                    (w, h),
                    s,
                    Motion {
                        phase: 0.75,
                        to: Act::Run(0),
                        ..Default::default()
                    },
                )
                .unwrap();
                let (_, _, dw, dh) = layout(&m, id, w, h, s).unwrap();
                assert!(
                    x >= 0 && x + f.w <= w && y >= 0 && y + f.h <= h,
                    "{pg:?}, id={id} at {w}x{h}, ({x},{y})={}x{}",
                    f.w,
                    f.h
                );
                for z in &f.hits {
                    let [x, y, a, b] = z.b;
                    assert!(
                        x >= 0 && y >= 0 && a > 0 && b > 0 && x + a <= dw && y + b <= dh,
                        "{pg:?} {z:?}"
                    );
                    assert_eq!(f.hit(x + a / 2, y + b / 2).a, z.a);
                    hits += 1;
                }
                assert!(f
                    .pix
                    .iter()
                    .all(|v| [0, 8, 16].into_iter().all(|n| ((v >> n) & 255) <= v >> 24)));
                count += 1;
            }
        }
    }
    println!("{count} rendered panels, {hits} hit targets");
}
#[test]
fn modes() {
    let mut m = model();
    m.p.mode = 3;
    assert!((1..5).all(|i| layout(&m, i, 1366, 768, 1.).is_none()));
    assert!(layout(&m, LEFT, 1366, 768, 1.).is_some());
    m.p.mode = 0;
    m.p.dock = false;
    assert!(layout(&m, DOCK, 1366, 768, 1.).is_none());
}
#[test]
fn damaged_settings_keep_the_last_good_copy() {
    let dir = std::env::temp_dir().join(format!("glassify-{}-broken", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("prefs.json");
    let mut p = Prefs {
        focus: 45,
        ..Prefs::default()
    };
    p.save(&path).unwrap();
    p.focus = 50;
    p.save(&path).unwrap();
    // A power cut leaves half a file behind.
    std::fs::write(&path, b"{\"focus\": 5").unwrap();
    let (back, first) = Prefs::load(&path);
    assert_eq!(back.focus, 45);
    assert!(!first);
    assert!(path.with_extension("broken.json").exists());
    // With no good copy at all it is still not a first start, so autostart
    // is not switched back on.
    std::fs::remove_file(path.with_extension("bak")).unwrap();
    std::fs::write(&path, b"garbage").unwrap();
    let (_, first) = Prefs::load(&path);
    assert!(!first);
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn older_settings_turn_the_side_widget_on_once() {
    let dir = std::env::temp_dir().join(format!("glassify-{}-older", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("prefs.json");
    // Settings written by 2.0.x have no version and the widget switched off.
    let mut old = serde_json::to_value(Prefs::default()).unwrap();
    old.as_object_mut().unwrap().remove("ver");
    old["widget"] = false.into();
    old["focus"] = 40.into();
    std::fs::write(&path, serde_json::to_vec(&old).unwrap()).unwrap();
    let (mut p, _) = Prefs::load(&path);
    assert!(p.widget);
    assert_eq!(p.focus, 40);
    // Switched off again by hand, it stays off.
    p.widget = false;
    p.save(&path).unwrap();
    let (p, _) = Prefs::load(&path);
    assert!(!p.widget);
    std::fs::remove_dir_all(dir).unwrap();
}
