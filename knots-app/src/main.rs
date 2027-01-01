// Hide the console window in release builds on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod beads;
mod color_box;
mod help;
mod library;
mod link;
mod loom_box;
mod maker;
mod platform;

/// The desktop program.
#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result<()> {
    let icon = image::load_from_memory(include_bytes!("../assets/icon.png")).map(|i| i.to_rgba8());
    let icon = icon.map_or(eframe::egui::IconData::default(), |i| eframe::egui::IconData {
        width: i.width(),
        height: i.height(),
        rgba: i.into_raw(),
    });
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_icon(icon)
            .with_title(app::TITLE)
            .with_inner_size([1300.0, 860.0])
            .with_min_inner_size([1000.0, 640.0]),
        ..Default::default()
    };
    // A design file can be given on the command line (or dropped on the .exe).
    let file = std::env::args_os().nth(1).map(std::path::PathBuf::from);
    eframe::run_native(
        app::TITLE,
        options,
        Box::new(|cc| Ok(Box::new(app::KnotApp::new(cc, file)))),
    )
}

/// The web page: draws the program into the page's canvas (see index.html).
#[cfg(target_arch = "wasm32")]
fn main() {
    use wasm_bindgen::JsCast;
    wasm_bindgen_futures::spawn_local(async {
        let document = web_sys::window().and_then(|w| w.document()).expect("no web page");
        // The version, on the browser's tab and in the bar above the program.
        document.set_title(&format!("Bunch-a-Knots {}", app::VERSION));
        if let Some(v) = document.get_element_by_id("version") {
            v.set_text_content(Some(&format!("Bunch-a-Knots {}", app::VERSION)));
        }
        let canvas = document
            .get_element_by_id("the_canvas_id")
            .and_then(|e| e.dyn_into::<web_sys::HtmlCanvasElement>().ok())
            .expect("index.html needs <canvas id=\"the_canvas_id\">");
        let started = eframe::WebRunner::new()
            .start(
                canvas,
                eframe::WebOptions::default(),
                Box::new(|cc| Ok(Box::new(app::KnotApp::new(cc, None)))),
            )
            .await;
        // Swap the "Loading…" text for the program, or show what went wrong.
        if let Some(loading) = document.get_element_by_id("loading_text") {
            match started {
                Ok(()) => loading.remove(),
                Err(e) => loading.set_inner_html(&format!(
                    "<p>Sorry, the program could not start in this browser.</p><p><small>{e:?}</small></p>"
                )),
            }
        }
    });
}
