use crate::model::*;
use fontdue::{Font, FontSettings, Metrics};
use image::{GenericImageView, RgbImage};
use std::collections::HashMap;
pub const W: u32 = 0xf6faff;
pub const INK: u32 = 0x101b33;
pub const SUB: u32 = 0xd1ddf1;
pub const ROSE: u32 = 0xffb4d1;
pub const SUN: u32 = 0xffd18e;
pub const MINT: u32 = 0x90f6d0;
pub const PAD: i32 = 14;
pub type Box4 = [i32; 4];
pub fn inside([x, y, w, h]: Box4, a: i32, b: i32) -> bool {
    a >= x && b >= y && a < x + w && b < y + h
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Hit {
    pub b: Box4,
    pub a: Act,
}
impl Hit {
    pub fn value(self, x: i32) -> i32 {
        ((x - self.b[0]) * 100 / self.b[2].max(1)).clamp(0, 100)
    }
}
#[derive(Default, Clone)]
pub struct Frame {
    pub w: i32,
    pub h: i32,
    pub pix: Vec<u32>,
    pub hits: Vec<Hit>,
}
impl Frame {
    pub fn blank(w: i32, h: i32) -> Self {
        Self {
            w,
            h,
            pix: vec![0; (w * h) as usize],
            hits: vec![],
        }
    }
    #[cfg(any(test, not(windows)))]
    pub fn hit(&self, x: i32, y: i32) -> Hit {
        self.hits
            .iter()
            .rev()
            .find(|z| inside(z.b, x, y))
            .copied()
            .unwrap_or_default()
    }
}
#[inline]
pub fn mix(a: u32, b: u32, t: u32) -> u32 {
    let t = t.min(256);
    let s = 256 - t;
    ((((a & 0xff00ff) * s + (b & 0xff00ff) * t) >> 8) & 0xff00ff)
        | ((((a & 0xff00) * s + (b & 0xff00) * t) >> 8) & 0xff00)
}
#[inline]
pub fn blend(p: u32, c: u32, a: u32) -> u32 {
    if a >= 255 {
        return 0xff000000 | c;
    }
    let t = 256 - a;
    let alpha = (p >> 24) * t / 256 + a;
    ((alpha.min(255)) << 24) | mix(p, c, a)
}
fn coord(v: i32, r: i32, len: i32) -> f32 {
    let s = v as f32 + 0.5;
    s - s.clamp(r as f32, (len - r) as f32)
}
#[inline]
fn edge(x: i32, y: i32, w: i32, h: i32, r: i32) -> f32 {
    if r == 0 {
        return 1.0;
    }
    let dx = coord(x, r, w);
    let dy = coord(y, r, h);
    r as f32 - (dx * dx + dy * dy).sqrt()
}
pub struct Art {
    fonts: [Font; 2],
    letters: HashMap<(usize, char, i32), (Metrics, Vec<u8>)>,
    atlas: image::RgbaImage,
    names: Vec<&'static str>,
    icons: HashMap<(&'static str, i32), Vec<u8>>,
    pub images: HashMap<String, Vec<u32>>,
    pub thumbs: Vec<RgbImage>,
    pub paper: Option<RgbImage>,
    pub epoch: usize,
    blurred: RgbImage,
    key: (usize, bool, usize, usize),
}
impl Art {
    pub fn new() -> Self {
        let fonts = [
            include_bytes!("../art/Inter_400Regular.ttf").as_slice(),
            include_bytes!("../art/Inter_700Bold.ttf").as_slice(),
        ]
        .map(|d| Font::from_bytes(d, FontSettings::default()).unwrap());
        let imgs: [&[u8]; 7] = [
            include_bytes!("../art/0.jpg"),
            include_bytes!("../art/1.jpg"),
            include_bytes!("../art/2.jpg"),
            include_bytes!("../art/3.jpg"),
            include_bytes!("../art/4.jpg"),
            include_bytes!("../art/5.jpg"),
            include_bytes!("../art/6.jpg"),
        ];
        Self {
            images: HashMap::new(),
            fonts,
            letters: HashMap::new(),
            atlas: image::load_from_memory(include_bytes!("../art/icons.png"))
                .unwrap()
                .into_rgba8(),
            names: include_str!("../art/icons.txt").lines().collect(),
            icons: HashMap::new(),
            thumbs: imgs
                .iter()
                .map(|d| image::load_from_memory(d).unwrap().into_rgb8())
                .collect(),
            paper: None,
            epoch: 0,
            blurred: RgbImage::new(1, 1),
            key: (50, false, 0, 0),
        }
    }
    fn backdrop(&mut self, p: &Prefs) {
        let k = (p.theme, p.system_bg, p.blur, self.epoch);
        if k == self.key {
            return;
        }
        self.key = k;
        let src = if p.system_bg {
            self.paper.as_ref().unwrap_or(&self.thumbs[p.theme])
        } else {
            &self.thumbs[p.theme]
        };
        let small = image::imageops::resize(src, 256, 144, image::imageops::FilterType::Triangle);
        self.blurred = image::imageops::blur(&small, [1.4, 4.8, 8.5][p.blur]);
    }
    fn glyph(&mut self, font: usize, c: char, sz: i32) -> &(Metrics, Vec<u8>) {
        if self.letters.len() > 5500 {
            self.letters.clear()
        }
        self.letters
            .entry((font, c, sz))
            .or_insert_with(|| self.fonts[font].rasterize(c, sz as f32))
    }
    pub fn icon(&mut self, id: &'static str, sz: i32) -> &[u8] {
        if self.icons.len() > 1000 {
            self.icons.clear()
        }
        self.icons.entry((id, sz)).or_insert_with(|| {
            let i = self.names.iter().position(|&s| s == id).unwrap_or(0) as u32;
            let area = self
                .atlas
                .view((i % 16) * 64, (i / 16) * 64, 64, 64)
                .to_image();
            image::imageops::resize(
                &area,
                sz as u32,
                sz as u32,
                image::imageops::FilterType::Triangle,
            )
            .pixels()
            .map(|p| p.0[3])
            .collect()
        })
    }
}
#[derive(Default)]
pub struct Base {
    sig: Vec<i32>,
    pub img: Frame,
}
#[derive(Clone, Copy, Default)]
pub struct Motion {
    pub from: Act,
    pub to: Act,
    pub phase: f32,
    pub pressed: Act,
    pub toggle: Option<usize>,
}
impl Motion {
    pub fn heat(self, a: Act) -> f32 {
        if a == Act::Idle {
            0.
        } else if self.to == a {
            self.phase
        } else if self.from == a {
            1. - self.phase
        } else {
            0.
        }
    }
}
pub struct Canvas<'a> {
    pub art: &'a mut Art,
    pub f: Frame,
    pub s: f32,
    pub a: u32,
    pub mo: Motion,
    pub w: i32,
}
pub fn px(v: i32, s: f32) -> i32 {
    (v as f32 * s).round() as i32
}
pub fn dims(w: i32, h: i32, s: f32) -> (i32, i32) {
    (px(w + PAD * 2, s), px(h + PAD * 2, s))
}
impl<'a> Canvas<'a> {
    pub fn start(
        art: &'a mut Art,
        base: &mut Base,
        p: &Prefs,
        mo: Motion,
        size: (i32, i32),
        s: f32,
        view: Box4,
    ) -> Self {
        let (w, h) = size;
        let (wp, hp) = dims(w, h, s);
        let [left, top, sw, sh] = view;
        let sig = vec![
            wp,
            hp,
            left,
            top,
            sw,
            sh,
            p.theme as i32,
            p.glass,
            p.blur as i32,
            p.system_bg as i32,
            art.epoch as i32,
        ];
        if sig != base.sig {
            base.sig = sig;
            art.backdrop(p);
            let mut f = Frame::blank(wp, hp);
            let pad = px(PAD, s);
            let (wi, hi) = (wp - 2 * pad, hp - 2 * pad);
            let r = px(if h < 85 { h / 2 } else { 34 }, s).min(wi.min(hi) / 2);
            let paper = art.blurred.as_raw();
            let shade = (201 - p.glass * 12 / 10) as u32;
            for j in 0..hp {
                for i in 0..wp {
                    let x = i - pad;
                    let y = j - pad;
                    let d = edge(x, y, wi, hi, r) / s;
                    let out = &mut f.pix[(j * wp + i) as usize];
                    if d < -0.5 {
                        let v = (1. + d / 14.).clamp(0., 1.);
                        *out = ((v * v * if y > hi / 2 { 73. } else { 42. }) as u32) << 24;
                        continue;
                    }
                    let u = x as f32 / wi as f32;
                    let v = y as f32 / hi as f32;
                    let refr = (1. - d.max(0.) / 12.).max(0.).powi(2);
                    let ix = ((left + i) as f32 + coord(x, r, wi) * refr * 0.74) * 255.
                        / sw.max(1) as f32;
                    let iy = ((top + j) as f32 + coord(y, r, hi) * refr * 0.74) * 143.
                        / sh.max(1) as f32;
                    let k = ((iy.clamp(0., 143.) as usize) * 256 + ix.clamp(0., 255.) as usize) * 3;
                    let rgb =
                        (paper[k] as u32) << 16 | (paper[k + 1] as u32) << 8 | paper[k + 2] as u32;
                    let mut c = mix(rgb, 0x07112d, shade);
                    let spec = (1. - u * 0.72 - v * 0.53).max(0.).powi(3);
                    let lit = (u - v).abs();
                    let glint = (1. - u) * (1. - v) + u * v;
                    c = mix(
                        c,
                        0xdeefff,
                        (spec * 44. + lit * 5. + refr * 26. * (1. + glint)) as u32,
                    );
                    if d < 1.6 {
                        c = mix(
                            c,
                            W,
                            ((1.6 - d).clamp(0., 1.) * (55. + glint * 146.)) as u32,
                        )
                    }
                    let alpha = (248. - (p.glass as f32) * 0.16) * (d + 0.5).clamp(0., 1.);
                    *out = blend(0, c, alpha as u32);
                }
            }
            base.img = f;
        }
        Self {
            art,
            f: base.img.clone(),
            s,
            a: THEMES[p.theme].1,
            mo,
            w,
        }
    }
    pub fn hit(&mut self, b: Box4, a: Act) {
        self.f.hits.push(Hit { b, a })
    }
    fn physical(&self, [x, y, w, h]: Box4) -> Box4 {
        let sc = |v| px(v, self.s);
        [sc(x + PAD), sc(y + PAD), sc(w), sc(h)]
    }
    // Single pass over a rounded rectangle. A thin light rim and a narrow inner
    // highlight follow the curvature and taper toward opposite corners.
    fn shape(&mut self, b: Box4, r: i32, c: u32, alpha: u32, glass: bool) {
        let [x, y, w, h] = self.physical(b);
        if w <= 0 || h <= 0 {
            return;
        }
        let r = px(r, self.s).min(w.min(h) / 2).max(0);
        let pitch = self.f.w;
        for j in 0..h {
            let opacity = if glass {
                alpha + ((h - j) * 14 / h) as u32
            } else {
                alpha
            };
            let row = ((y + j) * pitch + x) as usize;
            let v = j as f32 / h as f32;
            for i in 0..w {
                let t = &mut self.f.pix[row + i as usize];
                if i >= r && j >= r && i < w - r && j < h - r {
                    *t = blend(*t, c, opacity);
                    continue;
                }
                let d = edge(i, j, w, h, r) / self.s;
                if d <= -0.5 {
                    continue;
                }
                let coverage = (d + 0.5).min(1.);
                *t = blend(*t, c, (coverage * opacity as f32) as u32);
                if glass && d < 3.8 {
                    let u = i as f32 / w as f32;
                    let diagonal = (1. - u - v).abs();
                    let gloss = ((1.4 - d).clamp(0., 1.) * (24. + diagonal * 88.)
                        + (3.8 - d) * 2.7)
                        * coverage;
                    *t = blend(*t, W, gloss as u32);
                }
            }
        }
    }
    pub fn fill(&mut self, b: Box4, r: i32, c: u32, a: u32) {
        self.shape(b, r, c, a, false)
    }
    pub fn pane(&mut self, b: Box4, r: i32) {
        self.shape(b, r, 0x061433, 96, true)
    }
    pub fn lens(&mut self, b: Box4, r: i32, c: u32, a: u32) {
        self.shape(b, r, c, a, true)
    }
    fn mask(f: &mut Frame, x: i32, y: i32, w: i32, bits: &[u8], color: u32) {
        if w <= 0 {
            return;
        }
        for (j, row) in bits.chunks_exact(w as usize).enumerate() {
            let dy = y + j as i32;
            if dy < 0 || dy >= f.h {
                continue;
            }
            for (i, &a) in row.iter().enumerate() {
                let dx = x + i as i32;
                if a == 0 || dx < 0 || dx >= f.w {
                    continue;
                }
                let t = &mut f.pix[(dy * f.w + dx) as usize];
                *t = blend(*t, color, a as u32);
            }
        }
    }
    pub fn icon(&mut self, x: i32, y: i32, size: i32, id: &'static str, c: u32) {
        let [l, t, w, _] = self.physical([x, y, size, size]);
        let data = self.art.icon(id, w);
        Self::mask(&mut self.f, l, t, w, data, c)
    }
    pub fn text(&mut self, b: Box4, t: &str, sz: i32, c: u32, bold: bool, align: i32) {
        let [x, y, w, h] = self.physical(b);
        let sz = px(sz, self.s);
        let face = bold as usize;
        let mut chars = Vec::with_capacity(t.len());
        let mut width = 0.;
        for ch in t.chars() {
            let a = self.art.glyph(face, ch, sz).0.advance_width;
            if width + a > w as f32 + 0.3 {
                let ell = self.art.glyph(face, '…', sz).0.advance_width;
                while width + ell > w as f32 {
                    if let Some((_, prev)) = chars.pop() {
                        width -= prev
                    } else {
                        break;
                    }
                }
                chars.push(('…', ell));
                width += ell;
                break;
            }
            chars.push((ch, a));
            width += a;
        }
        let mut left = x as f32 + (w as f32 - width) * align as f32 / 2.;
        let baseline = y + (h as f32 * 0.5 + sz as f32 * 0.355).round() as i32;
        for (ch, advance) in chars {
            let (m, bits) = self.art.glyph(face, ch, sz);
            Self::mask(
                &mut self.f,
                left.round() as i32 + m.xmin,
                baseline - m.height as i32 - m.ymin,
                m.width as i32,
                bits,
                c,
            );
            left += advance;
        }
    }
    pub fn label(&mut self, b: Box4, t: &str, sz: i32, c: u32) {
        self.text(b, t, sz, c, false, 0)
    }
    pub fn bold(&mut self, b: Box4, t: &str, sz: i32, c: u32) {
        self.text(b, t, sz, c, true, 0)
    }
    pub fn mid(&mut self, b: Box4, t: &str, sz: i32, c: u32) {
        self.text(b, t, sz, c, true, 1)
    }
    pub fn button(&mut self, b: Box4, a: Act, id: &'static str, title: &str, active: bool) {
        let [x, y, w, h] = b;
        let k = self.mo.heat(a);
        let r = (h / 2).min(16);
        let pressed = self.mo.pressed == a;
        let tint = if active { self.a } else { W };
        let alpha = if active { 224 } else { 16 };
        self.lens(
            b,
            r,
            tint,
            alpha + (k * 22.) as u32 + if pressed { 9 } else { 0 },
        );
        let c = if active { INK } else { W };
        let lift = (k * 1.5) as i32 - if pressed { 2 } else { 0 };
        if id.is_empty() {
            self.mid([x + 3, y - lift, w - 6, h], title, 13, c)
        } else if title.is_empty() {
            let sz = (h - 10).min(20);
            self.icon(x + (w - sz) / 2, y + (h - sz) / 2 - lift, sz, id, c)
        } else {
            self.icon(x + 13, y + (h - 18) / 2 - lift, 18, id, c);
            self.bold([x + 40, y - lift, w - 45, h], title, 13, c)
        }
        self.hit(b, a)
    }
    pub fn bar(&mut self, b: Box4, val: i32, col: u32, action: Act) {
        let [x, y, w, h] = b;
        self.fill(b, h / 2, W, 38);
        let n = w * val.clamp(0, 100) / 100;
        if n > 0 {
            self.fill([x, y, n.max(h), h], h / 2, col, 255)
        }
        if action != Act::Idle {
            self.fill([x + n - 8, y + h / 2 - 8, 16, 16], 8, W, 255);
            self.hit([x, y - 12, w, h + 24], action)
        }
    }
    pub fn app_image(&mut self, b: Box4, key: &str) -> bool {
        let Some(data) = self.art.images.get(key) else {
            return false;
        };
        if data.len() != 1600 {
            return false;
        }
        let [x, y, w, h] = self.physical(b);
        for j in 0..h {
            for i in 0..w {
                let src = data[((j * 40 / h) * 40 + i * 40 / w) as usize];
                let alpha = src >> 24;
                if alpha == 0 {
                    continue;
                }
                let d = &mut self.f.pix[((y + j) * self.f.w + x + i) as usize];
                let channel = |n: u32| {
                    (((src >> n) & 255) + (((*d >> n) & 255) * (255 - alpha)) / 255).min(255)
                };
                *d = 0xff000000 | channel(16) << 16 | channel(8) << 8 | channel(0);
            }
        }
        true
    }
    pub fn picture(&mut self, b: Box4, id: usize, r: i32) {
        let [x, y, w, h] = self.physical(b);
        let r = px(r, self.s).min(w.min(h) / 2);
        let im = self.art.thumbs[id].as_raw();
        for j in 0..h {
            for i in 0..w {
                let d = edge(i, j, w, h, r);
                if d < 0. {
                    continue;
                }
                let k = ((j * 270 / h) * 480 + i * 480 / w) as usize * 3;
                let c = (im[k] as u32) << 16 | (im[k + 1] as u32) << 8 | im[k + 2] as u32;
                self.f.pix[((y + j) * self.f.w + x + i) as usize] = 0xff000000 | c;
            }
        }
    }
}
