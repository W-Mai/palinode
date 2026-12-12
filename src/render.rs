use crate::etch::{Plate, Plates};
use crate::letter::{CX, CY, EYES, Gesture, Letter, Life};
use crate::typecase::Typecase;
use mirui::prelude::*;
use mirui::render::command::{CompositeMode, DrawCommand};
use mirui::types::Transform;
use mirui::ui::view::PaintCtx;

pub struct Art {
    pub fonts: Typecase,
    pub insect: Plates,
    pub night: Plate,
    gene: u32,
    #[cfg(not(target_arch = "wasm32"))]
    press: Option<std::thread::JoinHandle<crate::etch::Print>>,
    cursor: Option<Pos>,
    down: bool,
}
impl Art {
    pub fn new() -> Self {
        Self {
            fonts: Typecase::new(),
            insect: crate::etch::Print::make(0).mount(),
            night: crate::etch::night(),
            gene: 0,
            #[cfg(not(target_arch = "wasm32"))]
            press: None,
            cursor: None,
            down: false,
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    pub fn update(&mut self, s: &Life) {
        if self.gene != s.gene {
            let gene = s.gene;
            self.gene = gene;
            self.press = Some(std::thread::spawn(move || crate::etch::Print::make(gene)));
        }
        if s.age() >= 0.99
            && let Some(job) = self.press.take()
        {
            self.insect = job.join().expect("printing the next generation").mount();
        }
    }
    #[cfg(target_arch = "wasm32")]
    pub fn update(&mut self, s: &Life) {
        // The standalone HTML version has no worker or cross-origin isolation.
        if self.gene != s.gene && s.age() >= 0.99 {
            self.insect = crate::etch::Print::make(s.gene).mount();
            self.gene = s.gene;
        }
    }
}
pub struct Gaze;
impl<B: Surface, F: RendererFactory<B>> mirui::app::plugin::Plugin<B, F> for Gaze {
    fn build(&mut self, _: &mut App<B, F>) {}
    fn on_event(
        &mut self,
        world: &mut mirui::ecs::World,
        event: &mirui::surface::InputEvent,
    ) -> bool {
        use mirui::surface::InputEvent::*;
        let a = world.resource_mut::<Art>().unwrap();
        match event {
            PointerDown { x, y, .. } | PointerMove { x, y, .. } | PointerUp { x, y, .. } => {
                a.cursor = Some((x.to_f32(), y.to_f32()));
                if !matches!(event, PointerMove { .. }) {
                    a.down = matches!(event, PointerDown { .. });
                }
            }
            PointerLeave { .. } | PointerCancel { .. } => {
                a.cursor = None;
                a.down = false;
            }
            _ => {}
        }
        false
    }
}
#[component]
pub struct Stage {
    pub book: model!(Letter),
}
#[view(component=Stage,priority=60,invalidation=Visual)]
pub fn wings(book: model!(component.book, watch(frame)), art: res!(Art), paint: paint!()) {
    book.inspect(|s| draw(paint, &art, s));
}
fn f(v: f32) -> Fixed {
    Fixed::from_f32(v)
}
fn point(x: f32, y: f32) -> Point {
    Point::new(f(x), f(y))
}
fn show(p: &mut PaintCtx<'_>, plate: &Plate, t: Transform, opa: u8) {
    p.draw(&DrawCommand::Blit {
        pos: point(plate.x, plate.y),
        size: point(plate.w, plate.h),
        transform: t,
        quad: None,
        texture: &plate.image,
        opa,
        radius: Fixed::ZERO,
        composite: CompositeMode::SourceOver,
    });
}
use mirui::render::font::Font;
use mirui::text::{FlowPoint, PositionedGlyph};
use std::f32::consts::{PI, TAU};
use unicode_segmentation::UnicodeSegmentation;
const RED: Color = Color::rgb(246, 55, 60);
const IVORY: Color = Color::rgb(246, 236, 222);
const PALE: Color = Color::rgb(205, 192, 189);
const DIM: Color = Color::rgb(154, 144, 151);
const BLACK: Color = Color::rgb(9, 8, 13);
fn unit(v: f32) -> f32 {
    v.clamp(0., 1.)
}
fn smooth(v: f32) -> f32 {
    let t = unit(v);
    t * t * (3. - 2. * t)
}
fn fade(v: f32) -> u8 {
    (unit(v) * 255.) as u8
}
type Pos = (f32, f32);

fn line(p: &mut PaintCtx<'_>, a: Pos, b: Pos, width: f32, color: Color, opa: u8) {
    p.draw(&DrawCommand::Line {
        p1: point(a.0, a.1),
        p2: point(b.0, b.1),
        transform: p.transform(),
        width: f(width),
        color,
        opa,
    });
}
fn fill(p: &mut PaintCtx<'_>, x: f32, y: f32, w: f32, h: f32, color: Color, opa: u8) {
    p.draw(&DrawCommand::Fill {
        area: Rect::new(f(x), f(y), f(w), f(h)),
        transform: p.transform(),
        quad: None,
        color,
        radius: Fixed::ZERO,
        opa,
    });
}
fn disc(p: &mut PaintCtx<'_>, (x, y): Pos, r: f32, color: Color, opa: u8) {
    p.draw(&DrawCommand::Fill {
        area: Rect::new(f(x - r), f(y - r), f(r * 2.), f(r * 2.)),
        transform: p.transform(),
        quad: None,
        color,
        radius: f(r),
        opa,
    });
}
fn ring(p: &mut PaintCtx<'_>, (x, y): Pos, r: f32, width: f32, color: Color, opa: u8) {
    p.draw(&DrawCommand::Arc {
        center: point(x, y),
        transform: p.transform(),
        radius: f(r),
        start_angle: Fixed::ZERO,
        end_angle: Fixed::from_int(360),
        width: f(width),
        color,
        opa,
    });
}
#[allow(clippy::too_many_arguments)]
fn label(
    p: &mut PaintCtx<'_>,
    font: &Font,
    text: &str,
    (x, y): Pos,
    sz: u16,
    space: f32,
    color: Color,
    opa: u8,
) {
    if opa == 0 || text.is_empty() {
        return;
    }
    let mut ft = font.clone();
    ft.size = sz;
    let mut span = Fixed::ZERO;
    let mut run =
        [PositionedGlyph::new(mirui::text::GlyphId::new(0), FlowPoint { x: 0, y: 0 }); 96];
    let mut n = 0;
    for ch in text.chars().take(run.len()) {
        let Some(id) = ft.map_char(ch).or_else(|| ft.map_char('□')) else {
            continue;
        };
        run[n] = PositionedGlyph::new(
            id,
            FlowPoint {
                x: span.to_bits(),
                y: 0,
            },
        );
        n += 1;
        span = span + ft.glyph_advance(id, sz).unwrap_or_default() + f(space);
    }
    if n == 0 {
        return;
    }
    let pos = point(x - (span.to_f32() - space) * 0.5, y - sz as f32 * 0.57);
    p.draw(&DrawCommand::GlyphRun {
        pos,
        transform: p.transform(),
        glyphs: &run[..n],
        font: &ft,
        color,
        opa,
    });
}

struct Pose {
    wings: [Transform; 4],
    thorax: Transform,
}
impl Pose {
    fn new(s: &Life) -> Self {
        let time = s.now as f32 * 0.001;
        let age = s.age();
        let fly = smooth(age / 1.08) * (1. - smooth((age - 1.08) / 0.99));
        let beat = 0.5 + 0.5 * (time * 2.26).sin();
        let pulse = s.flashes.last().map_or(0., |e| {
            let a = (s.now - e.at) as f32 * 0.001;
            let delay = if e.what == Gesture::Eat { 0.44 } else { 0. };
            let x = (a - delay).max(0.);
            (x * 10.).sin() * (-3.6 * x).exp()
        });
        let zoom = 1. - fly * 0.86;
        let sy = zoom;
        let sx =
            (1. - beat * 0.024 - pulse * 0.18 - fly * (0.51 + 0.36 * (age * 31.).sin())) * zoom;
        let cx = CX + fly * 76. * (age * 4.3).sin();
        let cy = CY + (time * 2.26).sin() * 2.45 - pulse * 5.0 - fly * 390.;
        let off = Transform::translate(f(cx), f(cy));
        let hinge = |dir: f32, angle: f32| {
            off.compose(&Transform::rotate_deg(f(angle * dir)))
                .compose(&Transform::scale(f(sx), f(sy)))
        };
        let a = 0.8 - 1.5 * beat - pulse * 7.3;
        let b = (time * 2.26 - 0.52).sin() * 0.64 + pulse * 4.6;
        let body = off.compose(&Transform::scale(f(zoom), f(zoom)));
        Self {
            wings: [hinge(-1., a), hinge(1., a), hinge(-1., b), hinge(1., b)],
            thorax: body,
        }
    }
    fn point(&self, i: usize) -> Pos {
        let idx = if matches!(i, 2 | 3 | 8 | 9) {
            2 + i % 2
        } else {
            i % 2
        };
        let (x, y) = EYES[i];
        let q = self.wings[idx].apply_point(point(x, y));
        (q.x.to_f32(), q.y.to_f32())
    }
}
pub fn hit(s: &Life, x: f32, y: f32) -> Option<usize> {
    if s.age() < 2.0 {
        return None;
    }
    let pose = Pose::new(s);
    (0..EYES.len()).find(|&i| {
        let (a, b) = pose.point(i);
        (x - a).hypot(y - b) < [53., 53., 40., 40., 25., 25., 26., 26., 26., 26., 24., 24.][i]
    })
}
fn dust(p: &mut PaintCtx<'_>, s: &Life) {
    let mut rng = crate::etch::Rng(730002);
    let t = s.now as f32 * 0.001;
    for i in 0..123 {
        let seed = rng.next();
        let age = (seed + t * (0.027 + 0.049 * rng.next())).fract();
        let y = 502. - age * 456.;
        let x = 540. + 418. * rng.signed() + (t * 0.7 + seed * 23.).sin() * 17.;
        let a = fade((PI * age).sin() * (0.3 + 0.16 * (t * 3. + x).cos()));
        disc(
            p,
            (x, y),
            if i % 6 == 0 { 1.6 } else { 0.8 },
            if i % 3 == 0 { RED } else { IVORY },
            a,
        )
    }
}
fn wings_and_echoes(p: &mut PaintCtx<'_>, art: &Art, s: &Life) {
    let pose = Pose::new(s);
    let t = s.now as f32 * 0.001;
    for j in [2, 3, 0, 1] {
        let plate = if j < 2 {
            &art.insect.front[j]
        } else {
            &art.insect.back[j - 2]
        };
        show(p, plate, pose.wings[j], 255);
    }
    show(p, &art.insect.center, pose.thorax, 255);
    if let Some((x, y)) = art.cursor.filter(|_| s.age() > 2.0) {
        for i in 0..4 {
            if s.word(i).is_some() {
                continue;
            }
            let (u, v) = pose.point(i);
            let d = (x - u).hypot(y - v).max(55.);
            let r = if i < 2 { 5. } else { 3. };
            let q = (u + r * (x - u) / d, v + r * (y - v) / d);
            disc(p, q, r * 2.8, BLACK, 237);
            disc(p, (q.0 - r * 0.6, q.1 - r * 0.8), r * 0.54, IVORY, 227);
        }
        if let Some(i) = hit(s, x, y) {
            let center = pose.point(i);
            let rad = if i < 2 {
                46.
            } else if i < 4 {
                32.
            } else {
                18.
            };
            ring(p, center, rad + 1. + 1.2 * (t * 7.).sin(), 1.2, IVORY, 210);
        }
    }
    for word in &s.words {
        let i = word.slot;
        let pos = pose.point(i);
        let voiced = s.current == Some(i);
        let pulse = (t * 4. + i as f32).sin() * 0.5 + 0.5;
        let size = if i < 2 {
            24.
        } else if i < 4 {
            20.
        } else {
            15.
        };
        let a = fade(smooth(((s.now - word.at) as f32 - 400.) / 190.));
        disc(p, pos, size * 0.89, BLACK, a);
        ring(p, pos, size * 0.91, 1., if voiced { IVORY } else { RED }, a);
        if voiced {
            ring(
                p,
                pos,
                size * 1.84 + 2. * pulse,
                1.3,
                RED,
                fade(pulse * 0.54),
            );
        }
        let first = word.text.graphemes(true).next().unwrap_or("");
        label(
            p,
            &art.fonts.song,
            if first.trim().is_empty() { "·" } else { first },
            pos,
            size as u16,
            0.,
            IVORY,
            a,
        );
    }

    for e in &s.flashes {
        let age = (s.now - e.at) as f32 * 0.001;
        let eye = pose.point(e.slot);
        let strength = 1. - smooth(age / 1.1);
        let mut rng = crate::etch::Rng(218571 + e.slot as u32 * 7);
        match e.what {
            Gesture::Eat | Gesture::Give => {
                let travel = |a: f32| {
                    let u = smooth(a / 0.64);
                    let u = if e.what == Gesture::Eat { u } else { 1. - u };
                    let k = 4. * u * (1. - u);
                    let side = if eye.0 < CX { -1. } else { 1. };
                    (
                        CX + (eye.0 - CX) * u + side * 65. * k,
                        526. + (eye.1 - 526.) * u + 22. * k,
                    )
                };
                let start = travel(age);
                for j in 0..44 {
                    let a = age - j as f32 * 0.006;
                    if !(0.0..0.69).contains(&a) {
                        continue;
                    }
                    let mut q = travel(a);
                    q.0 += rng.signed() * j as f32 * 0.39;
                    q.1 += rng.signed() * j as f32 * 0.37;
                    let z = 1. - j as f32 / 46.;
                    disc(
                        p,
                        q,
                        0.65 + z * 1.6,
                        if j % 3 == 0 { IVORY } else { RED },
                        fade(z),
                    );
                }
                let op = fade(1. - smooth((age - 0.42) / 0.24));
                if op > 0 {
                    disc(p, start, 20., BLACK, op);
                    ring(p, start, 20., 1., RED, op);
                    label(
                        p,
                        &art.fonts.song,
                        e.text.graphemes(true).next().unwrap_or(""),
                        start,
                        21,
                        0.,
                        IVORY,
                        op,
                    );
                }
            }
            Gesture::Free => {
                for i in 0..610 {
                    let a = unit(age / 1.55);
                    let theta = rng.next() * TAU;
                    let dx = 280. * rng.next();
                    let x = CX + theta.cos() * dx * (1. + a * 0.74) + a * 54. * (i as f32).sin();
                    let y = CY + 0.6 * dx * theta.sin() - a * 313. * rng.next();
                    disc(
                        p,
                        (x, y),
                        rng.next() * 2.2 + 0.5,
                        if i % 3 == 0 { RED } else { IVORY },
                        fade((a * PI).sin()),
                    );
                }
            }
            _ => {}
        }
        if e.what != Gesture::Free {
            let dt = age - if e.what == Gesture::Eat { 0.48 } else { 0. };
            if dt >= 0. {
                for j in 0..3 {
                    let u = unit(dt * 1.21 - j as f32 * 0.10);
                    if u > 0. && u < 1. {
                        ring(
                            p,
                            eye,
                            13. + u.sqrt() * 89.,
                            1.3,
                            if j == 1 { RED } else { IVORY },
                            fade(0.8 * (1. - u).powi(2)),
                        );
                    }
                }
                if e.what == Gesture::Sing
                    && strength > 0.
                    && s.flashes.last().is_some_and(|v| v.at == e.at)
                {
                    let word = e.text.graphemes(true).take(9).collect::<String>();
                    label(
                        p,
                        &art.fonts.song,
                        &word,
                        (CX, 138. - age * 20.),
                        25,
                        3.,
                        IVORY,
                        fade(strength),
                    );
                }
            }
        }
    }
}

fn draw(p: &mut PaintCtx<'_>, art: &Art, s: &Life) {
    p.set_background_handled(true);
    show(p, &art.night, Transform::IDENTITY, 255);
    dust(p, s);
    wings_and_echoes(p, art, s);
    let hover = |left: f32, top: f32, w: f32, h: f32| {
        art.cursor
            .is_some_and(|(x, y)| x >= left && x <= left + w && y >= top && y <= top + h)
    };
    let cn = &art.fonts.song;
    let latin = &art.fonts.mono;
    // Two vertical verses flank the specimen.
    for (x, verse) in [(63., "人会食言"), (1017., "蛾会记得")] {
        fill(p, x, 176., 1., 23., DIM, 100);
        fill(p, x, 331., 1., 23., DIM, 100);
        disc(p, (x, 205.), 1.4, RED, 236);
        disc(p, (x, 325.), 1.4, RED, 236);
        for (i, ch) in verse.chars().enumerate() {
            label(
                p,
                cn,
                ch.encode_utf8(&mut [0; 4]),
                (x, 224. + 27. * i as f32),
                15,
                0.,
                PALE,
                230,
            )
        }
    }
    label(p, cn, "食言", (85., 49.), 38, 9., IVORY, 255);
    label(p, latin, "PALINODE", (89., 84.), 11, 4.8, PALE, 249);
    fill(p, 139., 37., 17., 28., RED, 243);
    for i in 0..3 {
        let y = 42. + 8. * i as f32;
        line(p, (142., y), (153., y + 2.), 1.5, BLACK, 230);
        line(p, (147., y - 2.), (148., y + 5.), 1., BLACK, 240);
    }
    let t = s.now as f32 * 0.001;
    for i in 0..7 {
        let x = 861. + (i * 4) as f32;
        let h = if s.muted {
            1.
        } else {
            2. + (0.9 * t * 3. + i as f32 * 1.18).sin().abs() * 7.
        };
        fill(
            p,
            x,
            51. - h,
            1.6,
            h * 2.,
            if s.muted { DIM } else { RED },
            239,
        );
    }
    label(
        p,
        cn,
        if s.muted { "静音" } else { "有声" },
        (913., 50.),
        16,
        2.,
        IVORY,
        248,
    );
    fill(p, 949., 42., 1., 18., DIM, 111);
    label(
        p,
        cn,
        if s.confirm > s.now {
            "确认放生"
        } else {
            "放生"
        },
        (1000., 50.),
        16,
        2.,
        if s.confirm > s.now { RED } else { IVORY },
        248,
    );
    if hover(838., 20., 110., 68.) {
        fill(p, 856., 70., 74., 1., RED, 240);
    }
    if hover(958., 20., 114., 68.) {
        fill(p, 965., 70., 73., 1., RED, 240);
    }
    if s.confirm <= s.now {
        line(p, (1027., 55.), (1036., 46.), 1., PALE, 255);
        line(p, (1029., 46.), (1036., 46.), 1., PALE, 255);
        line(p, (1036., 46.), (1036., 53.), 1., PALE, 255);
    }
    for (x, w) in [(257., 278.), (545., 278.)] {
        fill(p, x, 582., w, 1., PALE, 103);
    }
    let initial = !s.touched && s.page == crate::letter::SEED;
    let msg = if s.confirm > s.now {
        "再点一次放生，将抹去这句话和所有翅上的字。".into()
    } else if s.full > s.now {
        "纸上写满了，先给它留个位置。".into()
    } else if s.age() < 2.3 {
        "这一只，已经带着你的话飞走了。".into()
    } else if s.busy {
        s.current
            .and_then(|slot| s.word(slot))
            .map(|w| {
                format!(
                    "回声   /   {}",
                    w.text.graphemes(true).take(23).collect::<String>()
                )
            })
            .unwrap_or_default()
    } else if let Some(w) = art
        .cursor
        .and_then(|(x, y)| hit(s, x, y))
        .and_then(|i| s.word(i))
    {
        format!(
            "点一下，取回「{}」",
            w.text.graphemes(true).take(20).collect::<String>()
        )
    } else if s.words.is_empty()
        && s.flashes
            .last()
            .is_some_and(|e| e.what == Gesture::Touch && e.text.is_empty())
    {
        "还没有回声。删掉一个字试试。".into()
    } else if s.verse > 0
        && s.page.is_empty()
        && s.words.is_empty()
        && s.released.is_some()
        && s.age() < 8.
    {
        "上一句话长成了这对翅膀。再写一句吧。".into()
    } else if s.page.len() >= 366 {
        format!("纸上还剩 {} 字节的位置。", 384 - s.page.len())
    } else if initial {
        "按下退格，把「不」喂给它。".into()
    } else if let Some(last) = s
        .flashes
        .last()
        .filter(|m| s.now - m.at < 1600 && m.what == Gesture::Give)
    {
        format!(
            "它把「{}」还给你了。",
            last.text.graphemes(true).take(14).collect::<String>()
        )
    } else if s.words.is_empty() {
        "写下不敢说的话，再把它删掉。".into()
    } else if s.words.len() == crate::letter::LIMIT {
        "翅膀已满。再喂一次，最早的那段就会消失。".into()
    } else if s.words.len() == 1 && s.newest().is_some_and(|w| w.text == "不") && s.page == "我想你"
    {
        "现在只剩真话了。点翅上的「不」，再说一次谎。".into()
    } else {
        "点翅上的字取回它，或按回车听一遍。".into()
    };
    disc(p, (540., 582.), 2., RED, 245);
    label(
        p,
        cn,
        &msg,
        (540., 605.),
        16,
        1.,
        if s.confirm > s.now { RED } else { PALE },
        255,
    );
    fill(p, 392., 638., 141., 43., Color::rgb(178, 32, 39), 255);
    if hover(365., 625., 174., 94.) {
        fill(
            p,
            392.,
            638.,
            141.,
            43.,
            if art.down { BLACK } else { RED },
            134,
        );
    }
    if hover(540., 625., 174., 94.) {
        fill(
            p,
            548.,
            638.,
            140.,
            43.,
            IVORY,
            if art.down { 74 } else { 40 },
        );
    }
    fill(p, 392., 638., 141., 1., RED, 212);
    let outline = [
        (429., 653.),
        (418., 653.),
        (412., 660.),
        (418., 667.),
        (429., 667.),
        (429., 653.),
    ];
    for edge in outline.windows(2) {
        line(p, edge[0], edge[1], 1., IVORY, 243);
    }
    line(p, (420., 657.), (425., 662.), 1., IVORY, 240);
    line(p, (420., 662.), (425., 657.), 1., IVORY, 240);
    label(p, cn, "喂它", (475., 658.), 18, 6., IVORY, 255);
    let rect = [
        (548., 638.),
        (688., 638.),
        (688., 681.),
        (548., 681.),
        (548., 638.),
    ];
    for edge in rect.windows(2) {
        line(p, edge[0], edge[1], 1., PALE, 159);
    }
    if s.busy {
        fill(p, 571., 654., 11., 11., IVORY, 246);
    } else {
        for i in 0..11 {
            fill(
                p,
                571. + i as f32,
                653. + 0.55 * i as f32,
                1.2,
                13. - i as f32 * 1.1,
                IVORY,
                253,
            );
        }
    }
    label(
        p,
        cn,
        if s.busy { "停下" } else { "回声" },
        (636., 658.),
        18,
        6.,
        IVORY,
        255,
    );
    label(
        p,
        latin,
        &format!("NO. {:03}", s.verse + 1),
        (78., 644.),
        11,
        2.,
        DIM,
        224,
    );
    label(
        p,
        cn,
        &format!("藏字   {:02}", s.count()),
        (82., 668.),
        16,
        2.,
        IVORY,
        242,
    );
    for i in 0..12 {
        let on = s.word(i).is_some();
        let h = if on { 12. } else { 5. };
        fill(
            p,
            46. + i as f32 * 6.,
            691. - h,
            2.,
            h,
            if on { RED } else { DIM },
            if on { 255 } else { 146 },
        );
    }
    label(p, cn, "划过翅膀，拨动回声", (954., 666.), 14, 1., PALE, 230);
}
