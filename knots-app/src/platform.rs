//! What differs between the desktop program and the web page, as in
//! Bunch-a-Beads: files, and work done in the background.
//!
//! * Desktop: the real disk, the computer's own dialogs, and a thread.
//! * Web: saving is a download, opening uploads a file, the design is kept in
//!   the browser between visits, and long work is done a little every frame.

pub use imp::*;

/// How a background job is getting on.
pub enum Poll<R> {
    Working,
    Done(R),
    /// Only a thread can fail by itself.
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    Failed,
}

/// What a file is wanted for.
#[derive(Clone, Copy, PartialEq)]
pub enum Want {
    Design,
    /// For a bead.
    Picture,
    Theme,
}

impl Want {
    /// What it's called in the dialog, and the ends of its files' names.
    fn kind(self) -> (&'static str, &'static [&'static str]) {
        match self {
            Want::Design => ("Bunch-a-Knots design or theme", &["knots", "knottheme"]),
            Want::Picture => ("Picture", &["png", "jpg", "jpeg"]),
            Want::Theme => ("Bunch-a-Knots theme", &["knottheme"]),
        }
    }
}

/// A file that was picked.
pub struct Picked {
    pub want: Want,
    pub name: String,
    pub bytes: Vec<u8>,
    /// Where it is, if it can be saved to again.
    pub from: Option<Place>,
}

#[cfg(not(target_arch = "wasm32"))]
mod imp {
    use super::{Picked, Poll, Want};
    use std::cell::RefCell;
    use std::path::PathBuf;

    pub const IS_WEB: bool = false;
    pub const SAVED: &str = "Saved";
    /// Where a file is.
    pub type Place = PathBuf;
    const MACHINE: &str = "loom-machine.txt";
    const THEMES: &str = "my-themes.txt";

    thread_local! {
        static PICKED: RefCell<Option<(PathBuf, Want)>> = const { RefCell::new(None) };
    }

    pub fn name_of(p: &Place) -> String {
        p.file_name().unwrap_or_default().to_string_lossy().into_owned()
    }
    pub fn read(p: &Place) -> Result<String, String> {
        std::fs::read_to_string(p).map_err(|e| e.to_string())
    }
    pub fn write(p: &Place, data: &[u8]) -> Result<(), String> {
        std::fs::write(p, data).map_err(|e| e.to_string())
    }
    pub fn ask_save(name: &str, what: &str, ext: &str) -> Option<Place> {
        let mut p = rfd::FileDialog::new()
            .add_filter(what, &[ext])
            .set_file_name(name)
            .save_file()?;
        if p.extension().is_none() {
            p.set_extension(ext);
        }
        Some(p)
    }
    /// Asks for a file to open; the answer comes through `opened`.
    pub fn ask_open(ctx: &eframe::egui::Context, want: Want) {
        let (what, ext) = want.kind();
        let f = rfd::FileDialog::new().add_filter(what, ext).pick_file();
        PICKED.with(|p| *p.borrow_mut() = f.map(|f| (f, want)));
        ctx.request_repaint();
    }
    /// The file that was picked.
    pub fn opened() -> Option<Picked> {
        let (p, want) = PICKED.with(|p| p.borrow_mut().take())?;
        // An unreadable file gives nothing, which is then reported as such.
        Some(Picked {
            want,
            name: name_of(&p),
            bytes: std::fs::read(&p).unwrap_or_default(),
            from: Some(p),
        })
    }
    /// Opens a saved file in the program the computer uses for it.
    pub fn show(p: &Place) {
        #[cfg(target_os = "windows")]
        let started = {
            use std::os::windows::process::CommandExt;
            const NO_WINDOW: u32 = 0x0800_0000;
            std::process::Command::new("cmd")
                .args(["/C", "start", ""])
                .arg(p)
                .creation_flags(NO_WINDOW)
                .spawn()
        };
        #[cfg(target_os = "macos")]
        let started = std::process::Command::new("open").arg(p).spawn();
        #[cfg(all(unix, not(target_os = "macos")))]
        let started = std::process::Command::new("xdg-open").arg(p).spawn();
        // It's saved either way, so nothing is lost if no program opens it.
        let _ = started;
    }
    /// The loom machine's settings and people's themes are in small files of the
    /// program's own.
    fn own_file(name: &str) -> Option<PathBuf> {
        let home = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
        let dir = home("APPDATA").or_else(|| Some(home("HOME")?.join(".config")))?;
        Some(dir.join("BunchAKnots").join(name))
    }
    pub fn keep_machine(text: &str) {
        keep_own(MACHINE, text);
    }
    /// Whether it worked.
    fn keep_own(name: &str, text: &str) -> bool {
        let Some(f) = own_file(name) else { return false };
        let _ = f.parent().map(std::fs::create_dir_all);
        // Written beside it first, so that there's always a whole one.
        let new = f.with_extension("new");
        std::fs::write(&new, text)
            .and_then(|_| std::fs::rename(&new, f))
            .is_ok()
    }
    pub fn keep_themes(text: &str) -> bool {
        keep_own(THEMES, text)
    }
    pub fn kept_themes() -> Option<String> {
        std::fs::read_to_string(own_file(THEMES)?).ok()
    }
    pub fn kept_machine() -> Option<String> {
        std::fs::read_to_string(own_file(MACHINE)?).ok()
    }
    pub fn keep(_: &str) {}
    pub fn kept() -> Option<String> {
        None
    }
    /// Web only: the design in the page's own address, the page's address,
    /// and a design put aside when a shared one was opened.
    pub fn linked() -> Option<String> {
        None
    }
    pub fn page_address() -> Option<String> {
        None
    }
    pub fn put_aside(_: &str) {}
    pub fn put_aside_earlier() -> Option<String> {
        None
    }

    /// Work on a thread of its own.
    pub struct Job<R>(Option<std::thread::JoinHandle<R>>);

    impl<R: Send + 'static> Job<R> {
        /// `step` is called until it gives an answer.
        pub fn new(mut step: impl FnMut() -> Option<R> + Send + 'static) -> Self {
            Job(Some(std::thread::spawn(move || loop {
                if let Some(r) = step() {
                    return r;
                }
            })))
        }
        pub fn poll(&mut self) -> Poll<R> {
            match self.0.take() {
                Some(h) if h.is_finished() => h.join().map_or(Poll::Failed, Poll::Done),
                Some(h) => {
                    self.0 = Some(h);
                    Poll::Working
                }
                None => Poll::Failed,
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod imp {
    use super::{Picked, Poll, Want};
    use std::cell::RefCell;
    use wasm_bindgen::JsCast;

    pub const IS_WEB: bool = true;
    pub const SAVED: &str = "Sent to your Downloads:";
    /// A download's name.
    pub type Place = String;
    /// The design's name in the browser's own storage.
    const KEEP: &str = "bunch-a-knots:design";
    const MACHINE: &str = "bunch-a-knots:loom-machine";
    const ASIDE: &str = "bunch-a-knots:before-link";
    const THEMES: &str = "bunch-a-knots:my-themes";

    thread_local! {
        static PICKED: RefCell<Option<Picked>> = const { RefCell::new(None) };
    }

    pub fn name_of(p: &Place) -> String {
        p.clone()
    }
    pub fn read(_: &Place) -> Result<String, String> {
        Err("not on the web".into())
    }
    /// Downloads the file.
    pub fn write(name: &Place, data: &[u8]) -> Result<(), String> {
        let go = || -> Option<()> {
            let parts = js_sys::Array::new();
            parts.push(&js_sys::Uint8Array::from(data));
            let blob = web_sys::Blob::new_with_u8_array_sequence(&parts).ok()?;
            let url = web_sys::Url::create_object_url_with_blob(&blob).ok()?;
            let link = web_sys::window()?.document()?.create_element("a").ok()?;
            let link = link.dyn_into::<web_sys::HtmlAnchorElement>().ok()?;
            link.set_href(&url);
            link.set_download(name);
            link.click();
            Some(())
        };
        go().ok_or_else(|| "the browser didn't allow the download".into())
    }
    pub fn ask_save(name: &str, _: &str, _: &str) -> Option<Place> {
        Some(name.into())
    }
    pub fn ask_open(ctx: &eframe::egui::Context, want: Want) {
        let (what, ext) = want.kind();
        // Phones may save a file with .txt on the end.
        let ext: Vec<&str> = ext
            .iter()
            .copied()
            .chain((want != Want::Picture).then_some("txt"))
            .collect();
        let dialog = rfd::AsyncFileDialog::new().add_filter(what, &ext);
        let ctx = ctx.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let Some(f) = dialog.pick_file().await else { return };
            let picked = Picked {
                want,
                name: f.file_name(),
                bytes: f.read().await,
                from: None,
            };
            PICKED.with(|p| *p.borrow_mut() = Some(picked));
            ctx.request_repaint();
        });
    }
    pub fn opened() -> Option<Picked> {
        PICKED.with(|p| p.borrow_mut().take())
    }
    /// The browser shows its downloads by itself.
    pub fn show(_: &Place) {}
    fn storage() -> Option<web_sys::Storage> {
        web_sys::window()?.local_storage().ok()?
    }
    pub fn keep(text: &str) {
        if let Some(s) = storage() {
            let _ = s.set_item(KEEP, text);
        }
    }
    pub fn kept() -> Option<String> {
        storage()?.get_item(KEEP).ok()?
    }
    pub fn keep_machine(text: &str) {
        if let Some(s) = storage() {
            let _ = s.set_item(MACHINE, text);
        }
    }
    pub fn kept_machine() -> Option<String> {
        storage()?.get_item(MACHINE).ok()?
    }
    /// Whether it worked: a browser may not allow it.
    pub fn keep_themes(text: &str) -> bool {
        storage().is_some_and(|s| s.set_item(THEMES, text).is_ok())
    }
    pub fn kept_themes() -> Option<String> {
        storage()?.get_item(THEMES).ok()?
    }
    /// The page's address, without what's after a #.
    pub fn page_address() -> Option<String> {
        let l = web_sys::window()?.location();
        Some(format!("{}{}", l.origin().ok()?, l.pathname().ok()?))
    }
    /// The design in the address the page was opened with. It's taken off the
    /// address, so reloading later keeps the changes made since.
    pub fn linked() -> Option<String> {
        let w = web_sys::window()?;
        let hash = w.location().hash().ok()?;
        if !hash.starts_with(crate::link::MARK) {
            return None;
        }
        let page = page_address()?;
        let _ = w
            .history()
            .ok()?
            .replace_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some(&page));
        Some(hash)
    }
    pub fn put_aside(text: &str) {
        if let Some(s) = storage() {
            let _ = s.set_item(ASIDE, text);
        }
    }
    pub fn put_aside_earlier() -> Option<String> {
        storage()?.get_item(ASIDE).ok()?
    }

    /// Work done one piece each frame, so the page stays alive.
    pub struct Job<R>(Box<dyn FnMut() -> Option<R>>);

    impl<R> Job<R> {
        pub fn new(step: impl FnMut() -> Option<R> + 'static) -> Self {
            Job(Box::new(step))
        }
        pub fn poll(&mut self) -> Poll<R> {
            (self.0)().map_or(Poll::Working, Poll::Done)
        }
    }
}
