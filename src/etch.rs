//! Generate the printing plates once. Each pair of wings has its own hinge.
//! All coordinates are in logical points relative to the thorax.
use mirui::render::texture::{ColorFormat, Texture};
use std::f32::consts::{PI, TAU};

pub type Rgb = [f32; 3];
const ASH: Rgb = [231., 226., 217.];
const IVORY: Rgb = [255., 247., 234.];
const BONE: Rgb = [184., 177., 178.];
const SOOT: Rgb = [14., 13., 20.];
const DARK: Rgb = [5., 4., 10.];
const BLOOD: Rgb = [229., 42., 50.];
const FLARE: Rgb = [255., 83., 65.];
fn mix(a: Rgb, b: Rgb, k: f32) -> Rgb {
    let k = k.clamp(0., 1.);
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * k)
}
fn light(a: Rgb, k: f32) -> Rgb {
    a.map(|v| v * k)
}
pub struct Rng(pub u32);
impl Rng {
    pub fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / u32::MAX as f32
    }
    pub fn signed(&mut self) -> f32 {
        self.next() * 2. - 1.
    }
}
pub struct Plate {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub image: Texture<'static>,
}
struct Sheet {
    width: i32,
    height: i32,
    x: f32,
    y: f32,
    d: f32,
    pixels: Vec<u8>,
}
impl Sheet {
    fn new(x: i32, y: i32, w: i32, h: i32, d: i32) -> Self {
        Self {
            x: x as f32,
            y: y as f32,
            width: w * d,
            height: h * d,
            d: d as f32,
            pixels: vec![0; (w * h * d * d * 4) as usize],
        }
    }
    fn ink(&mut self, x: i32, y: i32, col: Rgb, a: f32) {
        if x < 0 || x >= self.width || y < 0 || y >= self.height || a <= 0. {
            return;
        }
        let k = ((y * self.width + x) * 4) as usize;
        let p = &mut self.pixels[k..k + 4];
        let a = a.min(1.);
        let out = a + (p[3] as f32 / 255.) * (1. - a);
        for i in 0..3 {
            p[i] = (p[i] as f32 + (col[i] - p[i] as f32) * (a / out) + 0.5) as u8;
        }
        p[3] = (out * 255. + 0.5) as u8;
    }
    fn spot(&mut self, x: f32, y: f32, r: f32, c: Rgb, a: f32) {
        let (x, y, r) = ((x - self.x) * self.d, (y - self.y) * self.d, r * self.d);
        let rad = r + 0.5;
        for j in (y - rad).floor() as i32..=(y + rad) as i32 {
            for i in (x - rad).floor() as i32..=(x + rad) as i32 {
                let v = rad - ((i as f32 - x).powi(2) + (j as f32 - y).powi(2)).sqrt();
                if v > 0. {
                    self.ink(i, j, c, a * v.min(1.));
                }
            }
        }
    }
    fn line(&mut self, p: (f32, f32), q: (f32, f32), r: f32, c: Rgb, a: f32) {
        let (dx, dy) = (q.0 - p.0, q.1 - p.1);
        let n = ((dx.abs().max(dy.abs()) * self.d).ceil() as i32).max(1);
        for i in 0..n {
            let u = i as f32 / n as f32;
            self.spot(p.0 + dx * u, p.1 + dy * u, r, c, a)
        }
    }
    fn plate(self) -> Plate {
        Plate {
            x: self.x,
            y: self.y,
            w: self.width as f32 / self.d,
            h: self.height as f32 / self.d,
            image: Texture::from_vec(
                self.pixels,
                self.width as u16,
                self.height as u16,
                ColorFormat::RGBA8888,
            )
            .unwrap()
            .with_transient(false),
        }
    }
    fn pair(self) -> [Plate; 2] {
        let mut mirror = Self {
            width: self.width,
            height: self.height,
            x: -self.x - self.width as f32 / self.d,
            y: self.y,
            d: self.d,
            pixels: self.pixels.clone(),
        };
        for row in mirror.pixels.chunks_exact_mut(self.width as usize * 4) {
            for x in 0..self.width as usize / 2 {
                for i in 0..4 {
                    row.swap(x * 4 + i, row.len() - 4 - x * 4 + i);
                }
            }
        }
        [mirror.plate(), self.plate()]
    }
}

type Pt = (f32, f32);
fn curve(p: Pt, q: Pt, r: Pt, s: Pt, t: f32) -> Pt {
    let a = 1. - t;
    let (k, m, n, l) = (a * a * a, 3. * t * a * a, 3. * t * t * a, t * t * t);
    (
        k * p.0 + m * q.0 + n * r.0 + l * s.0,
        k * p.1 + m * q.1 + n * r.1 + l * s.1,
    )
}
const FORE: &[[Pt; 3]] = &[
    [(44., -69.), (103., -116.), (172., -143.)],
    [(234., -168.), (298., -190.), (365., -174.)],
    [(342., -171.), (331., -160.), (335., -136.)],
    [(312., -127.), (316., -110.), (316., -98.)],
    [(292., -89.), (296., -74.), (297., -64.)],
    [(278., -54.), (273., -39.), (277., -29.)],
    [(259., -23.), (247., -7.), (250., 2.)],
    [(232., 4.), (215., 18.), (214., 27.)],
    [(190., 26.), (174., 38.), (166., 46.)],
    [(139., 42.), (116., 51.), (100., 52.)],
    [(65., 45.), (34., 30.), (0., 0.)],
];
const HIND: &[[Pt; 3]] = &[
    [(78., -55.), (189., -57.), (229., -26.)],
    [(259., -1.), (263., 27.), (248., 49.)],
    [(231., 54.), (237., 75.), (221., 89.)],
    [(202., 92.), (208., 103.), (191., 120.)],
    [(163., 116.), (168., 145.), (146., 150.)],
    [(124., 156.), (129., 167.), (120., 176.)],
    [(101., 191.), (145., 211.), (143., 230.)],
    [(122., 219.), (90., 212.), (76., 182.)],
    [(62., 164.), (46., 173.), (36., 154.)],
    [(21., 145.), (8., 115.), (9., 85.)],
    [(12., 56.), (2., 42.), (0., 0.)],
];
fn vein(k: f32, r: f32, lower: bool) -> f32 {
    let waves = if lower { 10. } else { 15. };
    let u = k * waves + 0.25 * (r * 6. + k * 9.).sin() + 0.1 * (r * 11. + k * 13.).sin();
    (u * PI).sin().abs()
}
// A longitudinal coordinate and a distance from the serrated edge give
// bands that follow the actual outline, including the long hindwing tails.
fn wing(lower: bool, gene: u32) -> Sheet {
    let mut a = if lower {
        Sheet::new(-6, -65, 284, 306, 2)
    } else {
        Sheet::new(-6, -205, 388, 274, 2)
    };
    let mut rng = Rng((if lower { 0x94bffd23 } else { 0x738bbf1f }) ^ gene);
    let trait_at = |n: u32| {
        if gene == 0 {
            0.
        } else {
            ((gene >> n) & 255) as f32 / 127.5 - 1.
        }
    };
    let contour_bias = trait_at(0);
    let pattern = trait_at(13);
    let wingtip = trait_at(6);
    let shape = if lower { HIND } else { FORE };
    let mut contour = Vec::new();
    let mut p = (0., 0.);
    for &[q, r, s] in shape {
        for i in 0..400 {
            let (mut x, mut y) = curve(p, q, r, s, i as f32 / 400.);
            if lower {
                x += ((y - 122.).max(0.) * 0.52) * contour_bias;
                y -= ((y - 145.).max(0.) * 0.39) * (wingtip + wingtip.abs());
                y += x * 0.034 * pattern;
            } else {
                y += ((x - 204.).max(0.) * 0.104) * contour_bias;
                x += 0.09 * wingtip * (x - 200.).max(0.);
                y += 0.05 * pattern * x;
            }
            contour.push((x, y));
        }
        p = s;
    }
    const N: usize = 12000;
    let mut rays = vec![0.0_f32; N];
    let mut prev = None;
    for &(x, y) in &contour {
        if x < 0.2 {
            continue;
        }
        let h = x.hypot(y);
        let index = ((y.atan2(x) + 1.6) * 3500.) as usize;
        if let Some((i0, h0)) = prev {
            let (start, end) = (usize::min(i0, index), usize::max(i0, index));
            for (i, v) in rays.iter_mut().enumerate().take(end + 1).skip(start) {
                let t = (i as f32 - i0 as f32) / (index as f32 - i0 as f32 + 0.0001);
                *v = v.max(h0 + (h - h0) * t);
            }
        }
        prev = Some((index, h));
    }
    let lo = rays.iter().position(|v| *v > 1.).unwrap() as f32;
    let hi = rays.iter().rposition(|v| *v > 1.).unwrap() as f32;
    let mut noise = 0.;
    for (i, limit) in rays.iter().enumerate() {
        if *limit < 1. {
            continue;
        }
        let theta = i as f32 / 3500. - 1.6;
        let (s, c) = theta.sin_cos();
        let k = (i as f32 - lo) / (hi - lo);
        noise = noise * 0.91 + rng.signed() * 0.32;
        let length = limit + noise * 1.5 + rng.signed() * 1.2;
        let edge1 = if lower {
            0.695 + 0.08 * pattern
        } else {
            0.714 - 0.1 * contour_bias
        };
        let f = 0.84 + 0.25 * rng.next() + 0.06 * noise;
        let fib = rng.next();
        let mut dist = 1.;
        while dist < length {
            let (x, y) = (dist * c, dist * s);
            let r = dist / length;
            let v = vein(k, r, lower);
            let t = r
                + 0.011 * (k * 132. + r * 6.).sin()
                + 0.012 * (k * 36.).sin()
                + 0.009 * noise
                + 0.008 * rng.signed()
                + 0.009 * (x * 0.27 + y * 0.4).sin();
            let d = length - dist;
            let petal = ((k * if lower { 30. } else { 43. } + r).sin()).abs();
            let w = t + petal * (0.055 + 0.046 * wingtip) + 0.04 * pattern * (k * 54.).cos();
            let band = (0.5 + 0.5 * (w * 104. + k * 8.).sin()).powi(3);
            let mut col = if r < 0.11 {
                mix(SOOT, BONE, rng.next() * 0.5)
            } else if t < 0.34 {
                mix(
                    SOOT,
                    if lower { BLOOD } else { ASH },
                    (t * 1.8 - 0.15) * v + 0.14 * band,
                )
            } else if w < 0.418 + pattern * 0.073 {
                mix(DARK, ASH, 0.24 * band + 0.08 * petal)
            } else if t < edge1 {
                let l = if lower {
                    0.36 + v * 0.36
                } else {
                    0.69 + 0.24 * v
                };
                mix(SOOT, ASH, l - 0.15 * band - 0.14 * (t * 32. + k * 4.).sin())
            } else if w < 0.805 {
                mix(DARK, BONE, 0.07 + 0.24 * band)
            } else if w < 0.832 {
                mix(BLOOD, FLARE, v * 0.8)
            } else if t < 0.868 {
                mix(SOOT, BONE, 0.21 * v)
            } else {
                mix(SOOT, IVORY, (0.56 + v * 0.45) * (1. - band * 0.4))
            };
            if t > 0.87 && t < 0.976 && v > 0.67 {
                let cut = (t - 0.923).abs() * 18. + (1. - v) * 2.;
                if cut < 0.9 {
                    col = mix(SOOT, BLOOD, (1. - cut * 2.7).max(0.));
                }
            }
            if t > 0.845 && r < 0.9 && v < 0.34 {
                col = BONE;
            }
            if v < 0.073 && d > 2. {
                col = mix(DARK, col, 0.17);
            } else if v < 0.115 && d > 2. {
                col = mix(col, IVORY, 0.62);
            }
            if d < 2.6 {
                col = if d < 1.3 { ASH } else { DARK };
            }
            if lower && y > 164. {
                col = mix(col, BLOOD, 0.18 + (y - 164.) / 96.);
            }
            if r < 0.99 && !(0.032..=0.96).contains(&k) {
                col = mix(col, SOOT, 0.6);
            }
            let strength = (0.76 + 0.39 * rng.next() + 0.17 * fib) * f;
            a.spot(x, y, 0.40, light(col, strength), 1.);
            dist += 0.47;
        }
        if rng.next() < 0.18 {
            a.line(
                (length * c, length * s),
                ((length + 4. * fib) * c, (length + 4. * fib) * s),
                0.12,
                ASH,
                0.2 + 0.6 * fib,
            )
        }
    }
    // Overlapping scales along the veins and fringe.
    for _ in 0..46000 {
        let i = (lo + (hi - lo) * rng.next()) as usize;
        let dist = rays[i] * rng.next().sqrt();
        let theta = i as f32 / 3500. - 1.6;
        let (s, c) = theta.sin_cos();
        let len = (rng.next() * 3. + 0.65).min(dist);
        let col = if rng.next() < 0.46 { IVORY } else { DARK };
        a.line(
            (c * dist, s * dist),
            (c * (dist - len) - s * 0.42, s * (dist - len) + c * 0.42),
            0.12 + rng.next() * 0.24,
            col,
            rng.next() * 0.52,
        );
    }
    if lower {
        ocellus(&mut a, &mut rng, 109., 95., 32., 0.22);
        ocellus(&mut a, &mut rng, 55., 132., 9., 0.);
    } else {
        ocellus(&mut a, &mut rng, 174., -58., 48., -0.32);
        ocellus(&mut a, &mut rng, 279., -137., 15., -0.42);
    }
    a
}

fn ocellus(p: &mut Sheet, rng: &mut Rng, x: f32, y: f32, rad: f32, tilt: f32) {
    let (sn, cs) = tilt.sin_cos();
    let mut fall = 0.;
    for i in 0..(rad * 100.) as i32 {
        let t = i as f32 * TAU / (rad * 100.);
        let (s, c) = t.sin_cos();
        let (dx, dy) = (c * cs * 1.16 - s * sn * 0.89, c * sn * 1.16 + s * cs * 0.89);
        fall = fall * 0.84 + rng.signed() * 0.018;
        let edge = 1. + 0.04 * (t * 3.).sin() + 0.02 * (t * 9.).cos() + fall;
        let mut j = 0.;
        let grain = rng.next();
        while j < rad * 1.33 {
            let q = j / rad / edge;
            let r = j / rad;
            let iris = r + 0.018 * (t * 4.).sin() + 0.015 * grain;
            let mut col = if iris < 0.35 {
                DARK
            } else if iris < 0.40 {
                FLARE
            } else if iris < 0.65 {
                mix(BLOOD, FLARE, grain * 0.85)
            } else if iris < 0.68 {
                mix(SOOT, BLOOD, grain)
            } else if q < 0.85 {
                DARK
            } else if q < 0.90 {
                mix(DARK, ASH, grain)
            } else if q < 0.98 {
                IVORY
            } else if q < 1.06 {
                SOOT
            } else {
                mix(DARK, BONE, grain)
            };
            if r > 0.31 && r < 0.74 && s < (-0.70) && c < 0.58 && r < 0.74 - 0.1 * c {
                col = mix(col, IVORY, (-0.70 - s) * 3.0);
            }
            let opacity = if q < 1.06 {
                1.
            } else {
                ((1.28 - q) * 4.3).max(0.) * 0.62
            };
            let z = if r < 0.34 {
                1.
            } else {
                0.65 + grain * 0.39 + rng.next() * 0.19
            };
            p.spot(x + j * dx, y + j * dy, 0.34, light(col, z), opacity);
            j += 0.43;
        }
    }
    p.spot(x - rad * 0.19, y - rad * 0.145, rad * 0.051, IVORY, 0.95);
    p.spot(x - rad * 0.09, y - rad * 0.16, rad * 0.021, IVORY, 0.85);
}

fn body() -> Sheet {
    let mut p = Sheet::new(-135, -190, 270, 354, 2);
    let mut rng = Rng(0xeef0279a);
    for side in [-1., 1.] {
        let mut prev = (5. * side, -32.);
        for i in 1..=220 {
            let t = i as f32 / 220.;
            let (x, y) = curve((5., -29.), (15., -128.), (88., -117.), (108., -172.), t);
            let next = (x * side, y);
            let dx = next.0 - prev.0;
            let dy = next.1 - prev.1;
            let n = dx.hypot(dy).max(0.01);
            let c = if i > 195 { BLOOD } else { ASH };
            p.line(prev, next, 0.87 - 0.42 * t, c, 0.86);
            if i % 2 == 0 && t < 0.92 {
                let len = (t * PI).sin().powi(2) * (9. + 3. * rng.next()) + 0.7;
                for sign in [-1., 1.] {
                    p.line(
                        next,
                        (
                            next.0 + len * (sign * dy - dx * 0.85) / n,
                            next.1 + len * (-sign * dx - dy * 0.85) / n,
                        ),
                        0.24,
                        ASH,
                        0.32 + rng.next() * 0.58,
                    );
                }
            }
            prev = next;
        }
        p.spot(prev.0, prev.1, 1.4, FLARE, 1.);
        for (a, b, c) in [
            ((3., -10.), (24., -49.), (49., -66.)),
            ((6., 11.), (25., 47.), (20., 92.)),
            ((8., 24.), (38., 74.), (30., 123.)),
        ] {
            p.line((side * a.0, a.1), (side * b.0, b.1), 0.94, BONE, 0.95);
            p.line((side * b.0, b.1), (side * c.0, c.1), 0.53, BONE, 0.8);
        }
    }
    for j in (0..236).rev() {
        let y = j as f32 * 0.5 + 20.;
        let f = j as f32 / 236.;
        let w = 1.2 + (1. - f.powi(2)).sqrt() * 13.5 * (0.86 + 0.14 * (y * 0.57).sin());
        p.line((-w, y), (w, y), 0.58, SOOT, 1.);
        for _ in 0..58 {
            let ratio = rng.signed();
            let band = ((y + 4. * ratio.powi(2)) * 0.57).sin();
            let color = mix(
                SOOT,
                if f > 0.65 { BLOOD } else { ASH },
                (band + 0.5) * 0.49 + 0.23,
            );
            p.line(
                (w * ratio, y),
                (ratio * (w + 1.), y + 2. + 3. * rng.next()),
                0.31,
                light(
                    color,
                    (1.15 - ratio.abs() * 0.6) * (0.65 + 0.5 * rng.next()),
                ),
                0.97,
            );
        }
    }
    for j in (0..158).rev() {
        let y = j as f32 * 0.5 - 40.;
        let factor = (1. - (y / 40.).powi(2)).sqrt();
        let w = (16. + 5. * (y * 0.12).cos()) * factor;
        p.line((-w, y), (w, y), 0.84, SOOT, 1.);
        for _ in 0..69 {
            let t = rng.signed();
            let x = t * w;
            let band = ((y + t.abs() * 8.) * 0.33).sin();
            let shade = 0.16
                + (0.22 + 0.26 * band) * (1. - t.abs())
                + 0.4 * t.powi(4)
                + 0.38 * rng.signed();
            let c = if (y + 18.).abs() < 4. {
                BLOOD
            } else {
                mix(SOOT, IVORY, shade)
            };
            p.line(
                (x, y),
                (x + t * (6. + 2. * rng.next()), y + 2. + rng.next() * 10.),
                0.22,
                c,
                0.9,
            );
        }
    }
    for sign in [-1., 1.] {
        p.spot(sign * 8., -31., 5.4, SOOT, 1.);
        p.spot(sign * 8., -31., 4., BLOOD, 1.);
        p.spot(sign * 8. - 1., -32., 1.4, IVORY, 1.);
    }
    p
}

pub struct Plates {
    pub front: [Plate; 2],
    pub back: [Plate; 2],
    pub center: Plate,
}
pub struct Print {
    front: Sheet,
    back: Sheet,
    thorax: Sheet,
}
impl Print {
    pub fn make(gene: u32) -> Self {
        let mut print = Self {
            front: wing(false, gene),
            back: wing(true, gene),
            thorax: body(),
        };
        if gene != 0 {
            let palette = match gene % 4 {
                0 => [185., 75., 255.],
                1 => [91., 132., 255.],
                2 => [251., 63., 139.],
                _ => [247., 35., 60.],
            };
            for plate in [&mut print.front, &mut print.back, &mut print.thorax] {
                for pix in plate.pixels.chunks_exact_mut(4) {
                    if pix[3] == 0 {
                        continue;
                    }
                    let d = (pix[0] as f32 - pix[1] as f32).max(0.) / 210.;
                    let tone = (pix[1] as f32 * 0.68 + pix[2] as f32 * 0.32) / 255.;
                    let v = tone.powf(0.78 + ((gene >> 8) & 255) as f32 / 248.);
                    let col = mix([4., 3., 12.], [225., 224., 240.], v);
                    for k in 0..3 {
                        pix[k] = (col[k] + d * palette[k]) as u8;
                    }
                }
            }
        }
        print
    }
    pub fn mount(self) -> Plates {
        Plates {
            front: self.front.pair(),
            back: self.back.pair(),
            center: self.thorax.plate(),
        }
    }
}

pub fn night() -> Plate {
    let mut p = Sheet::new(0, 0, 1080, 720, 1);
    let mut rng = Rng(16376091);
    for j in 0..720 {
        for i in 0..1080 {
            let (x, y) = (i as f32 - 540., j as f32 - 253.);
            let len = x.hypot(y);
            let d = (x * 0.76).hypot(y * 1.04);
            let grain = rng.signed();
            let mut c = mix(
                [8., 8., 12.],
                [36., 24., 32.],
                (1. - d / 440.).max(0.).powi(2),
            );
            let k = (len - 173.).abs();
            c = mix(c, [95., 19., 26.], 0.3 * (-k * 0.019).exp());
            if len < 173. {
                let a = ((y + 173.) / 346.).clamp(0., 1.);
                let sun = mix([178., 29., 35.], [38., 9., 19.], a.powf(0.63));
                let m = 0.82 + 0.1 * (x * 0.019 + (0.035 * y).cos()).sin() + 0.11 * grain;
                c = mix(c, sun, m);
                if j % 3 == 0 {
                    c = light(c, 0.82);
                }
            }
            if k < 0.77 {
                c = mix(c, BLOOD, 1. - k);
            }
            if (len - 205.).abs() < 0.62 || (len - 211.).abs() < 0.45 {
                c = mix(c, BONE, 0.15)
            }
            let g = grain * 2.3 + rng.signed() * 1.7;
            p.ink(i, j, c.map(|v| v + g), 1.);
        }
    }
    for i in 0..360 {
        let theta = (i as f32).to_radians();
        let (s, c) = theta.sin_cos();
        let l = if i % 45 == 0 {
            14.
        } else if i % 5 == 0 {
            5.
        } else {
            1.5
        };
        let pos = |a: f32| (540. + a * c, 253. + a * s);
        p.line(pos(212.), pos(212. + l), 0.35, BONE, 0.38);
        if i % 45 == 0 {
            let (x, y) = pos(229.);
            p.spot(x, y, 1.2, BLOOD, 0.92);
        }
    }
    for _ in 0..2900 {
        let x = 540. + rng.signed() * 506.;
        let y = 270. + rng.signed() * 264.;
        let r = rng.next().powi(4);
        let c = if rng.next() > 0.82 { BLOOD } else { BONE };
        let edge = (y / 80.).min((528. - y) / 110.).clamp(0., 1.);
        p.spot(x, y, 0.6 * r + 0.13, c, edge * (0.06 + rng.next() * 0.49));
    }
    for (x, y) in [
        (157., 200.),
        (225., 358.),
        (428., 76.),
        (752., 423.),
        (867., 349.),
        (937., 152.),
        (386., 401.),
        (634., 42.),
        (493., 437.),
    ] {
        for i in -6_i32..7 {
            let f = (1. - i.abs() as f32 / 7.).powi(2) * 0.83;
            p.spot(x + i as f32, y, 0.48, IVORY, f);
            p.spot(x, y + i as f32, 0.48, IVORY, f);
        }
    }
    p.plate()
}
