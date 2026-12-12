//! Deterministic performance through the same retained tree, events and audio bus.
use super::*;
use mirui::audio::{AudioBank, AudioCommand, AudioMixer, AudioSink};
use mirui::input::event::input::{
    InputEvent, KEY_BACKSPACE, KEY_RETURN, PointerKind, TextCommitted,
};
use std::{cell::RefCell, io::Write, rc::Rc};
type Theatre = App<mirui::surface::framebuf::FramebufSurface<mirui::app::HeadlessFlush>>;
struct Recorder(Rc<RefCell<AudioMixer<8>>>);
impl AudioSink for Recorder {
    type Error = mirui::audio::MixerError;
    fn start(&mut self, _: &'static AudioBank) -> Result<(), Self::Error> {
        Ok(())
    }
    fn submit(&mut self, note: AudioCommand) -> Result<(), Self::Error> {
        self.0.borrow_mut().apply(note)
    }
}
pub fn key<B: Surface, F: RendererFactory<B>>(app: &mut App<B, F>, code: u32) {
    for pressed in [true, false] {
        app.send_input(InputEvent::Key {
            physical: None,
            code,
            pressed,
            modifiers: None,
            repeat: Some(false),
        });
    }
}
pub fn tap<B: Surface, F: RendererFactory<B>>(app: &mut App<B, F>, xy: (i32, i32)) {
    let (x, y) = (Fixed::from_int(xy.0), Fixed::from_int(xy.1));
    let kind = PointerKind::Mouse;
    app.send_input(InputEvent::PointerDown { kind, id: 0, x, y });
    app.send_input(InputEvent::PointerUp { kind, id: 0, x, y });
}
fn type_in(app: &mut Theatre, word: &'static str) {
    app.send_input(TextCommitted::new(word).into());
}
fn setup() -> (Theatre, Book, Rc<RefCell<AudioMixer<8>>>) {
    let mut app = App::headless(WIDTH, HEIGHT);
    let mixer = Rc::new(RefCell::new(AudioMixer::new(&music::BANK, 48000).unwrap()));
    app.add_plugin(AudioPlugin::new(Recorder(mixer.clone()), &music::BANK));
    app.add_resource(MonoClock::manual(0));
    let book = install(&mut app);
    app.advance_ms(32);
    (app, book, mixer)
}
fn snap(app: &mut Theatre, name: &str) {
    let tex = app.snapshot().unwrap().unwrap();
    let px = tex.read_pixels().unwrap();
    let file = std::fs::File::create(name).unwrap();
    let mut enc = png::Encoder::new(file, WIDTH as u32, HEIGHT as u32);
    enc.set_color(png::ColorType::Rgba);
    let mut w = enc.write_header().unwrap();
    w.write_image_data(px.bytes()).unwrap();
}
fn mouse(app: &mut Theatre, x: i32, y: i32, button: i8) {
    let (x, y, kind) = (Fixed::from_int(x), Fixed::from_int(y), PointerKind::Mouse);
    app.send_input(match button {
        1 => InputEvent::PointerDown { kind, id: 0, x, y },
        -1 => InputEvent::PointerUp { kind, id: 0, x, y },
        _ => InputEvent::PointerMove { kind, id: 0, x, y },
    });
}

// 25 frames per second. Only simulated edits go to the optional film.
pub fn perform() {
    use mirui::input::event::input::KEY_END;
    std::fs::create_dir_all(".local").unwrap();
    std::fs::create_dir_all("media").unwrap();
    let (mut app, book, mix) = setup();
    let mut audio = std::io::BufWriter::new(std::fs::File::create(".local/melody.pcm").unwrap());
    let mut video = std::io::stdout().lock();
    for frame in 0..435 {
        match frame {
            33 => key(&mut app, KEY_BACKSPACE),
            76..=90 => mouse(
                &mut app,
                590 - (frame - 76) * 16,
                430 - (frame - 76) * 16,
                0,
            ),
            94 => tap(&mut app, (366, 206)),
            119 => key(&mut app, KEY_END),
            129 | 144 | 153 | 168 => key(&mut app, KEY_BACKSPACE),
            198 => type_in(&mut app, "晚"),
            208 => type_in(&mut app, "安"),
            216 => type_in(&mut app, "。"),
            227 => mouse(&mut app, 400, 369, 1),
            228..=255 => {
                let phase = (frame - 228) as f32 / 27.;
                mouse(
                    &mut app,
                    (CX - 181. * (phase * std::f32::consts::PI).cos()) as i32,
                    (355. - 157. * (phase * std::f32::consts::TAU).sin().abs()) as i32,
                    0,
                )
            }
            256 => mouse(&mut app, 716, 353, -1),
            268 => key(&mut app, KEY_RETURN),
            341 => tap(&mut app, (999, 52)),
            364 => tap(&mut app, (999, 52)),
            376 => {
                app.send_input(InputEvent::PointerLeave {
                    kind: PointerKind::Mouse,
                    id: 0,
                });
            }
            _ => {}
        }
        app.world
            .resource_mut::<MonoClock>()
            .unwrap()
            .advance_ms(40);
        app.step();
        match frame {
            14 => snap(&mut app, "media/first.png"),
            67 => {
                assert_eq!(book.doc().read(str::to_owned), "我想你");
                snap(&mut app, "media/unsaid.png");
            }
            110 => assert_eq!(book.doc().read(str::to_owned), letter::SEED),
            225 => {
                assert_eq!(book.doc().read(str::to_owned), "晚安。");
                assert_eq!(book.inspect(|s| s.words.len()), 4);
                snap(&mut app, ".local/archive.png");
            }
            280 => assert!(book.inspect(|s| s.busy)),
            426 => {
                assert!(book.inspect(|s| s.verse == 1 && s.words.is_empty() && s.page.is_empty()));
                snap(&mut app, ".local/child.png");
            }
            _ => {}
        }
        let img = app.snapshot().expect("frame").unwrap();
        let pixels = img.read_pixels().unwrap();
        assert_eq!(pixels.stride(), WIDTH as usize * 4);
        video.write_all(pixels.bytes()).unwrap();
        let mut pcm = [0_i16; 1920];
        mix.borrow_mut().render_mono(&mut pcm);
        for n in pcm {
            audio.write_all(&n.to_le_bytes()).unwrap();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_responds_to_keyboard_taps_and_musical_drags() {
        let (mut app, book, mix) = setup();
        let before = app.snapshot().unwrap().unwrap();
        assert_eq!(book.doc().read(str::to_owned), "我不想你");
        key(&mut app, KEY_BACKSPACE);
        app.advance_ms(96);
        assert_eq!(book.doc().read(str::to_owned), "我想你");
        assert_eq!(book.inspect(|s| s.word(0).unwrap().text.clone()), "不");
        let after = app.snapshot().unwrap().unwrap();
        assert!(
            mirui::preview::diff_textures(&before, &after)
                .unwrap()
                .differing_pixels
                > 1000
        );
        let mut buf = [0i16; 4096];
        mix.borrow_mut().render_mono(&mut buf);
        assert!(buf.iter().any(|v| v.abs() > 50));
        app.run_timeline(SimTimeline::new(vec![SimAction::drag(
            (264, 206),
            (762, 206),
            660,
            mirui::anim::ease::linear,
        )]));
        assert!(book.inspect(|s| s.flashes.iter().any(|v| v.what == letter::Gesture::Sing)));
        assert_eq!(book.inspect(|s| s.count()), 1);
        tap(&mut app, (366, 206));
        app.advance_ms(32);
        assert_eq!(book.doc().read(str::to_owned), "我不想你");
        assert_eq!(book.inspect(|s| s.count()), 0);
        tap(&mut app, (452, 663));
        app.advance_ms(144);
        assert_eq!(book.doc().read(str::to_owned), "我想你");
        key(&mut app, KEY_RETURN);
        app.advance_ms(32);
        assert!(book.inspect(|s| s.busy));
        tap(&mut app, (907, 52));
        app.advance_ms(32);
        assert!(app.audio().unwrap().state().unwrap().muted);
        tap(&mut app, (999, 52));
        app.advance_ms(128);
        assert_eq!(book.inspect(|s| s.verse), 0);
        tap(&mut app, (999, 52));
        app.advance_ms(2100);
        assert!(book.doc().is_empty());
        assert!(book.inspect(|s| s.words.is_empty() && s.verse == 1 && s.gene != 0));
        app.render().unwrap();
    }

    fn fresh() -> (Theatre, Book) {
        let mut app = App::headless(80, 64);
        let book = app.add_model(Letter::default()).finish();
        (app, book)
    }
    #[test]
    fn hidden_words_return_in_any_order() {
        for order in [
            [0, 1, 2],
            [0, 2, 1],
            [1, 0, 2],
            [1, 2, 0],
            [2, 0, 1],
            [2, 1, 0],
        ] {
            let (_guard, book) = fresh();
            for i in [12, 9, 6] {
                book.erase(TextSelection {
                    anchor: i,
                    cursor: i,
                });
            }
            assert_eq!(book.doc().read(str::to_owned), "我");
            for slot in order {
                book.touch(slot, true)
            }
            assert_eq!(book.doc().read(str::to_owned), letter::SEED);
        }
    }
    #[test]
    fn repeated_characters_and_replacements_are_local() {
        let (_guard, book) = fresh();
        book.doc().set_text("我不想想你").unwrap();
        book.changed(Some(12));
        book.doc().replace(6..9, "").unwrap();
        book.changed(Some(6));
        book.doc().replace(6..9, "恨").unwrap();
        book.changed(Some(9));
        book.touch(0, true);
        assert_eq!(book.doc().read(str::to_owned), "我不想恨你");
    }
    #[test]
    fn eviction_and_capacity_failure_preserve_the_remaining_eyes() {
        let (_guard, book) = fresh();
        let text = "我不想你，真的一点都不想，真的真的。";
        book.doc().set_text(text).unwrap();
        book.changed(None);
        for _ in 0..15 {
            let n = book.doc().len();
            book.erase(TextSelection {
                anchor: n,
                cursor: n,
            });
        }
        assert_eq!(book.inspect(|s| s.words.len()), letter::LIMIT);
        let cap = book.doc().len();
        book.doc().set_capacity(cap).unwrap();
        book.touch(0, true);
        assert_eq!(book.inspect(|s| s.words.len()), letter::LIMIT);
        assert_eq!(book.doc().len(), cap);
    }
}
