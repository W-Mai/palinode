//! Coverage masks from a local face or the embedded OFL subset.
use ab_glyph_rasterizer::{Point, Rasterizer, point};
use mirui::prelude::Fixed;
use mirui::render::font::{
    Font, FontFaceId, FontMetrics, FontProvider, FontSurfaceId, GlyphId, GlyphSurface, RasterGlyph,
};
use std::{cell::OnceCell, rc::Rc, sync::OnceLock};
use ttf_parser::{Face, OutlineBuilder};

struct Pen {
    r: Rasterizer,
    s: f32,
    x: f32,
    y: f32,
    head: Point,
    tail: Point,
}
impl Pen {
    fn pt(&self, x: f32, y: f32) -> Point {
        point(self.s * x - self.x, self.y - self.s * y)
    }
}
impl OutlineBuilder for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.head = self.pt(x, y);
        self.tail = self.head;
    }
    fn line_to(&mut self, x: f32, y: f32) {
        let end = self.pt(x, y);
        self.r.draw_line(self.tail, end);
        self.tail = end;
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let end = self.pt(x, y);
        self.r.draw_quad(self.tail, self.pt(x1, y1), end);
        self.tail = end;
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let end = self.pt(x, y);
        self.r
            .draw_cubic(self.tail, self.pt(x1, y1), self.pt(x2, y2), end);
        self.tail = end;
    }
    fn close(&mut self) {
        self.r.draw_line(self.tail, self.head);
        self.tail = self.head;
    }
}

struct Stamp {
    key: u32,
    x: f32,
    y: f32,
    w: u32,
    h: u32,
    mask: Vec<u8>,
}
struct FaceCache {
    face: Face<'static>,
    id: u64,
    slots: Vec<OnceCell<Stamp>>,
}
impl FaceCache {
    fn scale(&self, sz: u16) -> f32 {
        sz as f32 / self.face.units_per_em() as f32
    }
    fn stamp(&self, glyph: GlyphId, sz: u16) -> Option<&Stamp> {
        let g = ttf_parser::GlyphId(glyph.value());
        let key = (u32::from(sz) << 16) | u32::from(g.0);
        let start = (key.wrapping_mul(2654435761) >> 19) as usize;
        for n in 0..self.slots.len() {
            let cell = &self.slots[(start + n) % self.slots.len()];
            if let Some(s) = cell.get() {
                if s.key == key {
                    return Some(s);
                }
                continue;
            }
            let s = self.scale(sz);
            let bb = self.face.glyph_bounding_box(g)?;
            let x = (bb.x_min as f32 * s).floor();
            let y = (bb.y_max as f32 * s).ceil();
            let w = (bb.x_max as f32 * s - x).ceil() as u32;
            let h = (y - bb.y_min as f32 * s).ceil() as u32;
            if w == 0 || h == 0 || w > 512 || h > 512 {
                return None;
            }
            let mut pen = Pen {
                r: Rasterizer::new(w as usize, h as usize),
                s,
                x,
                y,
                head: point(0., 0.),
                tail: point(0., 0.),
            };
            self.face.outline_glyph(g, &mut pen)?;
            let mut mask = vec![0; (w * h) as usize];
            pen.r.for_each_pixel(|i, v| mask[i] = (v * 299.) as u8);
            return Some(cell.get_or_init(|| Stamp {
                key,
                x,
                y,
                w,
                h,
                mask,
            }));
        }
        None
    }
}
impl FontProvider for FaceCache {
    fn face_id(&self) -> FontFaceId {
        FontFaceId::new(self.id)
    }
    fn map_char(&self, ch: char) -> Option<GlyphId> {
        self.face.glyph_index(ch).map(|g| GlyphId::new(g.0))
    }
    fn glyph_advance(&self, g: GlyphId, sz: u16) -> Option<Fixed> {
        Some(Fixed::from_f32(
            self.face
                .glyph_hor_advance(ttf_parser::GlyphId(g.value()))? as f32
                * self.scale(sz),
        ))
    }
    fn raster(&self, g: GlyphId, sz: u16, out: u16) -> Option<RasterGlyph<'_>> {
        let s = self.stamp(g, out)?;
        let k = sz as f32 / out as f32;
        Some(RasterGlyph {
            surface: GlyphSurface::new(
                &s.mask,
                s.w,
                s.h,
                s.w,
                mirx::image::SampleLayout::A8,
                mirx::types::ByteAlignment::ONE,
                FontSurfaceId::new((self.id << 32) | u64::from(s.key)),
            )
            .ok()?,
            region: Some(mirx::image::Region::new(0, 0, s.w, s.h).ok()?),
            representation: mirx::font::FontRepresentation::coverage(8, out, s.w * s.h).ok()?,
            offset_x: Fixed::from_f32(s.x * k),
            offset_y: Fixed::from_f32(s.y * k),
        })
    }
    fn metrics(&self, sz: u16) -> FontMetrics {
        let k = sz as f32;
        FontMetrics {
            ascender: Fixed::from_f32(k * 0.91),
            descender: Fixed::from_f32(-k * 0.23),
            line_height: Fixed::from_f32(k * 1.14),
        }
    }
}

pub struct Typecase {
    pub song: Font,
    pub mono: Font,
}
fn load(store: &'static OnceLock<Vec<u8>>, id: u64, candidates: &[&str], slot: u32) -> Font {
    let bytes = store.get_or_init(|| {
        candidates
            .iter()
            .find_map(|path| {
                let data = std::fs::read(path).ok()?;
                Face::parse(&data, 0).ok()?;
                Some(data)
            })
            .unwrap_or_default()
    });
    let face = Face::parse(bytes, slot)
        .or_else(|_| Face::parse(bytes, 0))
        .or_else(|_| Face::parse(include_bytes!("../assets/PalinodeSC.ttf"), 0))
        .expect("Bundled Chinese face");
    let slots = (0..8192).map(|_| OnceCell::new()).collect();
    Font {
        family: if id == 90 { "Song" } else { "Type" }.into(),
        size: 16,
        provider: Rc::new(FaceCache { face, id, slots }),
    }
}
impl Typecase {
    pub fn new() -> Self {
        static SONG: OnceLock<Vec<u8>> = OnceLock::new();
        static TYPE: OnceLock<Vec<u8>> = OnceLock::new();
        #[cfg(target_arch = "wasm32")]
        return Self {
            song: load(&SONG, 90, &[], 0),
            mono: load(&TYPE, 91, &[], 0),
        };
        #[cfg(not(target_arch = "wasm32"))]
        {
            let custom = std::env::var("PALINODE_FONT").unwrap_or_default();
            let song = load(
                &SONG,
                90,
                &[
                    &custom,
                    "/System/Library/Fonts/Supplemental/Songti.ttc",
                    "/System/Library/Fonts/STHeiti Light.ttc",
                    "/usr/share/fonts/opentype/noto/NotoSerifCJK-Regular.ttc",
                    "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
                    "C:/Windows/Fonts/simsun.ttc",
                ],
                if custom.is_empty() { 2 } else { 0 },
            );
            let mono = load(
                &TYPE,
                91,
                &[
                    "/System/Library/Fonts/Menlo.ttc",
                    "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
                    "C:/Windows/Fonts/consola.ttf",
                    &custom,
                    "/usr/share/fonts/opentype/noto/NotoSerifCJK-Regular.ttc",
                    "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
                ],
                0,
            );
            Self { song, mono }
        }
    }
}
