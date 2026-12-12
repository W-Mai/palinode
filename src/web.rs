//! Keep the same Mirui tree, selection model and synthesis bank in the browser.
use super::*;
use mirui::audio::WebAudioSink;
use mirui::render::web_canvas::WebCanvasRendererFactory;
use mirui::surface::web_canvas::WebCanvasSurface;
use wasm_bindgen::prelude::*;
use web_sys::HtmlCanvasElement;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console, js_name = error)]
    fn log_error(text: &str);
}

#[wasm_bindgen]
pub struct Player {
    app: App<WebCanvasSurface, WebCanvasRendererFactory>,
    book: Book,
}

#[wasm_bindgen]
impl Player {
    #[wasm_bindgen(constructor)]
    pub fn new(canvas: HtmlCanvasElement) -> Result<Self, JsError> {
        std::panic::set_hook(Box::new(|info| log_error(&info.to_string())));
        let surface = WebCanvasSurface::new(canvas);
        surface.set_logical_size(Some((WIDTH, HEIGHT)));
        let mut app = App::with_factory(surface, WebCanvasRendererFactory::new());
        app.add_plugin(StdInstantClockPlugin)
            .add_plugin(AudioPlugin::new(WebAudioSink::new(), &music::BANK));
        let book = install(&mut app);
        app.prepare_text_layout()
            .map_err(|err| JsError::new(&format!("{err:?}")))?;
        Ok(Self { app, book })
    }
    pub fn tick(&mut self) -> bool {
        self.app.step()
    }
    pub fn status(&self) -> String {
        self.book.inspect(|s| {
            format!(
                "第 {} 代，翅上 {} 段。{}{}",
                s.verse + 1,
                s.words.len(),
                if s.busy { "正在回唱。" } else { "" },
                if s.muted { "已静音。" } else { "" }
            )
        })
    }
}
