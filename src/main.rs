#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod etch;
#[cfg(not(target_arch = "wasm32"))]
mod icon;
mod letter;
mod music;
#[cfg(not(target_arch = "wasm32"))]
mod rehearsal;
mod render;
mod typecase;
#[cfg(target_arch = "wasm32")]
mod web;

#[cfg(target_arch = "wasm32")]
fn main() {}

use letter::{CX, CY, Letter};
use mirui::app::plugins::{AudioPlugin, StdInstantClockPlugin};
use mirui::audio::AudioHandle;
use mirui::core::cache::MaxSize;
use mirui::ecs::DeltaTimeMs;
use mirui::input::event::{
    focus::FocusState,
    gesture::{DragMove, DragStart, Tap},
};
use mirui::prelude::*;
use mirui::render::font::FontManager;
#[cfg(not(target_arch = "wasm32"))]
use mirui::surface::sdl::SdlSurface;
use mirui::ui::{
    IgnoreHitTest,
    widgets::{
        ParagraphStyle, Placeholder, Text, TextAlign, TextEditing, TextInput, TextSelection,
    },
};
#[cfg(not(target_arch = "wasm32"))]
use mirui::{app::plugins::FrameRateCapPlugin, audio::SdlAudioSink};
use render::{Art, Stage};

const WIDTH: u16 = 1080;
const HEIGHT: u16 = 720;
type Book = <Letter as mirui::core::model::BindType>::Shared;

#[event]
fn committed(book: model!(Letter), node: entity!(), fields: query!(TextEditing)) {
    book.changed(fields.get(node).map(|edit| edit.cursor()));
}

#[system(order=Animation)]
fn pulse(
    delta: res!(DeltaTimeMs),
    stages: query!(Stage),
    inputs: query!(mut TextEditing),
    art: res!(mut Art),
) {
    if let Some(stage) = stages.into_iter().next() {
        if let Some(sel) = stage.book.selection() {
            for input in inputs {
                let _ = input.set_selection(sel);
            }
        }
        stage.book.step(u32::from(delta.0.clamp(1, 75)));
        stage.book.inspect(|s| art.update(s));
    }
}
#[event]
fn pick(book: model!(Letter), event: event!(Tap), fields: query!(TextEditing)) {
    let (x, y) = (event.x.to_f32(), event.y.to_f32());
    if book.inspect(|s| s.age() < 2.) {
        return;
    }
    if let Some(i) = book.inspect(|s| render::hit(s, x, y)) {
        book.touch(i, true);
        return;
    }
    if y < 90. && x > 956. {
        book.release();
    } else if y < 90. && x > 839. {
        book.toggle();
    } else if y > 625. && (365.0..540.).contains(&x) {
        if let Some(input) = fields.into_iter().next() {
            book.erase(input.selection());
        }
    } else if y > 625. && (540.0..716.).contains(&x)
        || (x - CX).abs() < 32. && (y - CY).abs() < 100.
    {
        book.listen();
    }
}
#[event]
fn strike(book: model!(Letter), event: event!(DragStart)) {
    book.stroke(None);
    book.stroke(book.inspect(|s| render::hit(s, event.x.to_f32(), event.y.to_f32())));
}
#[event]
fn play_wings(book: model!(Letter), event: event!(DragMove)) {
    book.stroke(book.inspect(|s| render::hit(s, event.x.to_f32(), event.y.to_f32())));
}

#[compose]
fn compose(book: model!(Letter), arc: PathId) {
    let mut edit = TextEditing::new(book.doc());
    edit.set_selection(TextSelection {
        anchor: 3,
        cursor: 6,
    })
    .unwrap();
    ui! {
        View(id:"field",width:Dimension::FULL,height:Dimension::FULL,bg_color:Color::rgb(9,9,14)){
            View(id:"stage", style:StylePreset::OVERLAY)[
                Stage{book:book.clone()},PointerFocus::Preserve,
            ] on Tap(pick::callback(book.clone())) on DragStart(strike::callback(book.clone()))
              on DragMove(play_wings::callback(book.clone()))
              on DragEnd {book.stroke(None);}
              on DragCancel {book.stroke(None);}
            Text(id:"halo", style:StylePreset::OVERLAY, font_size:14,
                text_color:Color::rgb(250,215,198),capacity:512,
                text: ${ book.path_text() },path:TextPath::new(arc),paragraph:ParagraphStyle::label().with_align(TextAlign::Center))[IgnoreHitTest]
            TextInput(
                id:"paper",position:Position::Absolute,top:519,height:54,
                left:${540-book.span()/2},width:${book.span()},
                font_size:30,text_color:Color::rgb(248,239,225),
                cursor_color:Color::rgb(249,58,65),
                placeholder_color:Color::rgb(157,144,150),
                focus_border_color:Color::rgba(242,45,49,133),
                padding:Padding::all(12)
            )[edit,Placeholder::new("写一句心里话")]
                on TextEditing::Changed(committed::callback(book.clone()))
                on TextEditing::SelectionChanged {
                    if event.anchor != 3 || event.cursor != 6 { book.move_caret(); }
                }
                on TextEditing::Submitted{book.listen();}
        }
    };
}

fn install<B: Surface, F: RendererFactory<B>>(app: &mut App<B, F>) -> Book {
    app.with_default_widgets()
        .with_default_systems()
        .with_input_method(InputMethod::native());
    let art = Art::new();
    app.with_fonts(FontManager::new(MaxSize::Unbound, art.fonts.song.clone()));
    app.add_resource(art);
    app.add_plugin(render::Gaze);
    app.with_widget(render::wings::view())
        .add_system(pulse::system());
    let root = app.spawn_root().id();
    let book = app.add_model(Letter::default()).finish();
    if let Some(out) = app.world.resource::<AudioHandle>().cloned() {
        book.on_effect(move |note: &letter::Note| match *note {
            letter::Note::Play(what, seed) => {
                for tone in music::chord(what, seed) {
                    out.tone(tone);
                }
            }
            letter::Note::Mute(v) => {
                out.stop_all();
                out.set_muted(v);
            }
        })
        .unwrap();
    }
    let mut path = Path::new();
    let point = |x, y| Point::new(Fixed::from_int(x), Fixed::from_int(y));
    path.move_to(point(386, 119))
        .cubic_to(point(466, 48), point(614, 48), point(694, 119));
    let arc = app.paths().insert(path).unwrap();
    app.compose(root, compose(book.clone(), arc));
    let id = app.find_by_id("paper").unwrap();
    app.world.resource_mut::<FocusState>().unwrap().focused = Some(id);
    book
}
#[cfg(not(target_arch = "wasm32"))]
fn main() {
    if std::env::args().nth(1).as_deref() == Some("--icon") {
        return icon::family();
    }
    if std::env::args().nth(1).as_deref() == Some("--rehearse") {
        return rehearsal::perform();
    }
    let mut app = App::new(SdlSurface::new("食言   ／   PALINODE", WIDTH, HEIGHT));
    app.add_plugin(StdInstantClockPlugin)
        .add_plugin(FrameRateCapPlugin::new(50))
        .add_plugin(AudioPlugin::new(SdlAudioSink::new(), &music::BANK));
    let book = install(&mut app);
    if std::env::args().nth(1).as_deref() == Some("--smoke") {
        let now = std::time::Instant::now();
        for frame in 0..140 {
            assert!(!app.tick(), "Window closed during the smoke test");
            match frame {
                8 => rehearsal::key(&mut app, mirui::input::event::input::KEY_BACKSPACE),
                32 => assert_eq!(book.doc().read(str::to_owned), "我想你"),
                33 | 42 => rehearsal::tap(&mut app, (999, 52)),
                _ => {}
            }
        }
        assert!(book.inspect(|s| s.verse == 1 && s.age() > 1.8));
        let audio = app.audio().unwrap().state().unwrap();
        println!(
            "desktop run  {:.1} fps, {:?}, focus {:?}, active {}",
            140. / now.elapsed().as_secs_f32(),
            audio.output,
            app.world.resource::<FocusState>().unwrap().focused,
            book.frame()
        );
        assert!(matches!(
            audio.output,
            mirui::audio::AudioOutputState::Ready
        ));
        assert!(book.frame() > 0);
        return;
    }
    app.run();
}
