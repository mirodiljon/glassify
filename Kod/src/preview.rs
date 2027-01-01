use crate::{glass::*, model::*, ui::*};
use image::RgbImage;
use std::time::Instant;
fn compose(img: &mut RgbImage, f: &Frame, x: i32, y: i32) {
    for j in 0..f.h {
        for i in 0..f.w {
            let Some(p) = img.get_pixel_mut_checked((x + i) as u32, (y + j) as u32) else {
                continue;
            };
            let c = f.pix[(j * f.w + i) as usize];
            let a = 255 - (c >> 24);
            for k in 0..3 {
                p[k] = (((c >> (16 - k * 8)) & 255) + p[k] as u32 * a / 255).min(255) as u8
            }
        }
    }
}
pub fn run() {
    let mut m = Model::new(Prefs::default());
    let mut art = Art::new();
    m.now = Clock {
        y: 2027,
        m: 1,
        d: 1,
        wd: 5,
        h: 11,
        min: 40,
    };
    m.user = "Foydalanuvchi".into();
    m.stats = Metrics {
        cpu: Some(14),
        disk: Some(32),
        mem: Some(43),
        volume: Some(56),
        battery: Some(86),
        light: Some(65),
        mute: false,
    };
    m.p.city = Some(0);
    m.weather = Some((6, 2));
    m.p.tasks = vec![
        ("Robotni sinovdan o‘tkazish".into(), false),
        ("Yangi loyihani ko‘rib chiqish".into(), true),
    ];
    let mut bases: Vec<Base> = (0..6).map(|_| Base::default()).collect();
    let desk = image::open("../Fonlar/Okean.jpg").unwrap().into_rgb8();
    let (w, h) = (1440, 900);
    if std::env::args().any(|v| v == "--demo") {
        movie(&mut m, &mut art, &desk);
        return;
    }
    for page in [
        Page::Home,
        Page::Settings,
        Page::Focus,
        Page::Themes,
        Page::Apps,
        Page::Center,
        Page::Calendar,
        Page::City,
        Page::Mode,
        Page::Power,
        Page::Music,
        Page::Closed,
    ] {
        m.open(page);
        m.p.widget = page == Page::Closed;
        let mut im = image::imageops::resize(
            &desk,
            w as u32,
            h as u32,
            image::imageops::FilterType::Triangle,
        );
        for id in 0..6 {
            if let Some((x, y, f)) = draw(
                &mut art,
                &mut bases[id],
                &m,
                id,
                (w, h),
                1.,
                Motion::default(),
            ) {
                compose(&mut im, &f, x, y)
            }
        }
        im.save(format!("../{page:?}.png")).unwrap();
    }
    m.open(Page::Home);
    for id in [POP, DOCK] {
        let mut ns = vec![];
        for i in 0..250 {
            let start = Instant::now();
            let phase = ease((i % 20) as f32 / 19.);
            let f = draw(
                &mut art,
                &mut bases[id],
                &m,
                id,
                (w, h),
                1.,
                Motion {
                    to: Act::Run(0),
                    phase,
                    ..Motion::default()
                },
            );
            std::hint::black_box(f);
            ns.push(start.elapsed().as_micros());
        }
        ns.sort();
        println!("layer {id} n=250 median={} us p95={} us", ns[125], ns[237]);
    }
}
// Deterministic demonstration of the shared renderer. No Windows actions are invoked.
fn pointer(img: &mut RgbImage, x: i32, y: i32, click: bool) {
    let points = [
        (0, 0),
        (1, 27),
        (8, 21),
        (14, 32),
        (19, 29),
        (13, 19),
        (23, 18),
    ];
    let test = |x: i32, y: i32| {
        let mut b = false;
        for (i, &(u, v)) in points.iter().enumerate() {
            let (a, t) = points[(i + 1) % points.len()];
            if (v > y) != (t > y) && x < (a - u) * (y - v) / (t - v) + u {
                b = !b
            }
        }
        b
    };
    for j in -1..34 {
        for i in -1..25 {
            let inside = test(i, j);
            if inside || test(i - 1, j) || test(i + 1, j) || test(i, j - 1) || test(i, j + 1) {
                let p = if inside {
                    if click {
                        [129, 239, 255]
                    } else {
                        [255, 255, 255]
                    }
                } else {
                    [13, 14, 34]
                };
                img.put_pixel((x + i) as u32, (y + j) as u32, image::Rgb(p))
            }
        }
    }
}
fn movie(m: &mut Model, art: &mut Art, desk: &RgbImage) {
    use std::io::Write;
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    let mut bases: Vec<Base> = (0..6).map(|_| Base::default()).collect();
    let bg = image::imageops::resize(desk, 1440, 900, image::imageops::FilterType::Triangle);
    let keys = [
        (0, 570, 820),
        (15, 635, 820),
        (29, 745, 820),
        (43, 860, 824),
        (56, 860, 824),
        (112, 348, 598),
        (133, 348, 598),
        (174, 588, 338),
        (190, 588, 338),
        (228, 660, 338),
        (255, 625, 338),
        (289, 1017, 391),
        (305, 1017, 391),
        (340, 477, 680),
        (358, 477, 680),
        (403, 823, 353),
        (423, 823, 353),
        (448, 1029, 266),
        (466, 1029, 266),
        (518, 1265, 720),
        (540, 1265, 720),
    ];
    let mut mos = [Motion::default(); 6];
    let mut changed = [0i32; 6];
    let mut oldpage = Page::Closed;
    let mut start = 0;
    for f in 0..540i32 {
        let mut frame = bg.clone();
        let pair = keys
            .windows(2)
            .find(|a| a[0].0 <= f && a[1].0 >= f)
            .unwrap();
        let (t0, x0, y0) = pair[0];
        let (t1, x1, y1) = pair[1];
        let t = (f - t0) as f32 / (t1 - t0) as f32;
        let v = t * t * (3. - 2. * t);
        let (x, y) = (
            x0 + ((x1 - x0) as f32 * v).round() as i32,
            y0 + ((y1 - y0) as f32 * v).round() as i32,
        );
        let page = match f {
            0..=51 => Page::Closed,
            52..=125 => Page::Home,
            126..=350 => Page::Settings,
            351..=455 => Page::Themes,
            _ => Page::Home,
        };
        if oldpage != page {
            m.open(page);
            oldpage = page;
            start = f;
            mos[POP] = Motion::default();
        }
        if (190..=255).contains(&f) {
            m.p.glass = ((x - 389) * 100 / 298).clamp(0, 100)
        }
        if f == 297 {
            m.change(Act::Toggle(2), 0);
            changed[POP] = f;
            mos[POP].toggle = Some(2);
        }
        if f == 413 {
            m.change(Act::Theme(2), 0)
        }
        let click = [52, 126, 297, 351, 413, 456]
            .iter()
            .any(|n| *n >= f && *n < f + 6)
            || (190..=255).contains(&f);
        for i in 0..6 {
            let mut mo = mos[i];
            mo.phase = ease((f - changed[i]) as f32 / 8.);
            mo.pressed = if click { mo.to } else { Act::Idle };
            if let Some((dx, mut dy, mut layer)) =
                draw(art, &mut bases[i], m, i, (1440, 900), 1., mo)
            {
                let a = layer.hit(x - dx - PAD, y - dy - PAD).a;
                if mo.to != a {
                    mos[i] = Motion {
                        from: mo.to,
                        to: a,
                        ..Motion::default()
                    };
                    changed[i] = f
                }
                if i == POP && (f - start) < 10 {
                    let p = ease((f - start) as f32 / 9.3);
                    dy += ((1. - p) * 14.) as i32;
                    let alpha = (60. + p * 195.) as u32;
                    for c in &mut layer.pix {
                        *c = ((*c >> 24) * alpha / 255) << 24 | mix(0, *c, alpha)
                    }
                }
                compose(&mut frame, &layer, dx, dy);
            }
        }
        pointer(&mut frame, x, y, click);
        out.write_all(frame.as_raw()).unwrap();
    }
}
