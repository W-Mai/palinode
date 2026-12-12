//! Render the same etched specimen directly into the macOS icon family.
use crate::etch::Print;
use std::path::Path;

pub fn family() {
    let dir = Path::new(".local/palinode.iconset");
    std::fs::create_dir_all(dir).unwrap();
    let insect = Print::make(0).mount();
    let layers = insect
        .back
        .iter()
        .chain(insect.front.iter())
        .chain([&insect.center])
        .map(|p| (p, p.image.read_pixels().unwrap()))
        .collect::<Vec<_>>();
    let mut rgba = vec![0u8; 1024 * 1024 * 4];
    for j in 0..1024 {
        for i in 0..1024 {
            let u = i as f32 - 512.;
            let v = j as f32 - 512.;
            let edge = ((u / 418.).powi(5).abs() + (v / 418.).powi(5).abs()).powf(0.2);
            let opacity = (1.5 + (1. - edge) * 369.).clamp(0., 1.);
            if opacity == 0. {
                continue;
            }
            let moon = 1. - (u.hypot(v + 16.) - 299.).clamp(0., 1.);
            let mut rgb = [
                15. + moon * (139. - v * 0.15),
                12. + moon * 9.,
                19. + moon * 14.,
            ];
            if edge > 0.991 {
                rgb = [75., 64., 75.]
            }
            let x = u / 1.09;
            let y = v / 1.22 + 26.;
            for (p, pixels) in &layers {
                if x < p.x || x >= p.x + p.w || y < p.y || y >= p.y + p.h {
                    continue;
                }
                let c = pixels.get_pixel(((x - p.x) * 2.) as i32, ((y - p.y) * 2.) as i32);
                for (d, value) in rgb.iter_mut().zip([c.r, c.g, c.b]) {
                    *d += (value as f32 - *d) * c.a as f32 / 255.;
                }
            }
            let k = (j * 1024 + i) * 4;
            rgba[k..k + 4].copy_from_slice(&[
                rgb[0] as u8,
                rgb[1] as u8,
                rgb[2] as u8,
                (opacity * 255.) as u8,
            ]);
        }
    }
    for size in [16, 32, 128, 256, 512] {
        for scale in 1..=2 {
            let side = size * scale;
            let stride = 1024 / side;
            let mut out = Vec::with_capacity(side * side * 4);
            for y in 0..side {
                for x in 0..side {
                    let mut c = [0u32; 4];
                    for j in 0..stride {
                        for i in 0..stride {
                            let k = ((y * stride + j) * 1024 + x * stride + i) * 4;
                            for idx in 0..4 {
                                c[idx] += rgba[k + idx] as u32;
                            }
                        }
                    }
                    out.extend(c.map(|v| (v / (stride * stride) as u32) as u8));
                }
            }
            let suffix = if scale == 2 { "@2x" } else { "" };
            let file =
                std::fs::File::create(dir.join(format!("icon_{size}x{size}{suffix}.png"))).unwrap();
            let mut enc = png::Encoder::new(file, side as u32, side as u32);
            enc.set_color(png::ColorType::Rgba);
            let mut w = enc.write_header().unwrap();
            w.write_image_data(&out).unwrap();
        }
    }
}
