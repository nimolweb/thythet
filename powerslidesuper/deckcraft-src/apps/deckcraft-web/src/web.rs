//! The browser shell: web `Services`, drag-and-drop, and the eframe web runner.

use deckcraft_engine::Session;
use deckcraft_ui_egui::{Inbox, InboxEvent, InboxFile, Services, SlideApp};
use wasm_bindgen::JsCast as _;

#[path = "bible_data.rs"]
mod bible_data;
#[path = "smart_english.rs"]
mod smart_english;

#[path = "song_generate.rs"]
mod song_generate;
use song_generate::SongGenerator;

#[path = "song_v2.rs"]
mod song_v2;
use song_v2::SongTools;
#[path = "quick_format.rs"]
mod quick_format;

use serde_json::json;
use std::{cell::RefCell, collections::HashMap, rc::Rc};

const PRESENTATION_EXTS: &[&str] = &["deckcraft", "pptx", "potx", "ppsx", "txt", "md"];
const PICTURE_EXTS: &[&str] = &["png", "jpg", "jpeg", "gif", "webp", "bmp", "tif", "tiff"];
const AUDIO_EXTS: &[&str] = &["wav", "mp3", "m4a", "aac", "flac", "ogg", "opus", "aif", "aiff"];
const VIDEO_EXTS: &[&str] = &["mp4", "m4v", "mov", "webm"];
const CANVAS_ID: &str = "deckcraft_canvas";
const LOADING_ID: &str = "deckcraft_loading";

thread_local! {
    static FONT_REPAINT_CONTEXT: RefCell<Option<egui::Context>> = const { RefCell::new(None) };
    static DESKTOP_UI_FONT_PENDING: RefCell<Option<String>> = const { RefCell::new(None) };
    static DESKTOP_UI_FONT_SAVE_RESULT: RefCell<Option<(String, bool)>> = const { RefCell::new(None) };
    static DESKTOP_UI_FONT_REINSTALL: RefCell<bool> = const { RefCell::new(false) };
    static DESKTOP_UI_FONT_CATALOG_REFRESH: RefCell<bool> = const { RefCell::new(false) };
    static CLOUD_OPEN_PENDING: RefCell<Vec<(String, String, String)>> = const { RefCell::new(Vec::new()) };
    static CLOUD_LIST_PENDING: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    static DESKTOP_RECENT_PENDING: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    static CLOUD_NAME_PENDING: RefCell<Vec<(u64, String, bool)>> = const { RefCell::new(Vec::new()) };
    static CLOUD_EXPORT_PENDING: RefCell<Vec<(u64, String, String)>> = const { RefCell::new(Vec::new()) };
    static DESKTOP_SAVE_AS_PENDING: RefCell<bool> = const { RefCell::new(false) };
    // Same-origin Tahoe presenter <-> independent audience browser window.
    static AUDIENCE_LOAD_PENDING: RefCell<Vec<(String, String, usize)>> = const { RefCell::new(Vec::new()) };
    static AUDIENCE_REMOTE_PENDING: RefCell<Vec<(usize, String)>> = const { RefCell::new(Vec::new()) };
    static AUDIENCE_EXPORT_PENDING: RefCell<bool> = const { RefCell::new(false) };
    static LIVE_LOAD_PENDING: RefCell<Vec<(String, String, usize)>> = const { RefCell::new(Vec::new()) };
    static LIVE_UPDATE_PENDING: RefCell<Vec<(String, String, usize)>> = const { RefCell::new(Vec::new()) };
    static LIVE_SNAPSHOT_PENDING: RefCell<bool> = const { RefCell::new(false) };
    static LIVE_SAVE_PENDING: RefCell<bool> = const { RefCell::new(false) };
    static LIVE_FLUSH_PENDING: RefCell<bool> = const { RefCell::new(false) };
    static LIVE_FORCE_PENDING: RefCell<bool> = const { RefCell::new(false) };
    static DETACH_PENDING: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    static SCRIPTURE_PENDING: RefCell<Vec<(String, String, bool)>> = const { RefCell::new(Vec::new()) };
    static SCRIPTURE_PARSE_PENDING: RefCell<Vec<(String, String)>> = const { RefCell::new(Vec::new()) };
    static SCRIPTURE_ENABLED: RefCell<Option<bool>> = const { RefCell::new(None) };
    static REMOTE_SMART_PENDING: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    static REMOTE_SMART_RESULT: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// Receive only same-origin messages from Tahoe's parent app window.
fn install_cloud_open_receiver() {
    let Some(window) = web_sys::window() else { return };
    let origin = window.location().origin().unwrap_or_default();
    let callback = wasm_bindgen::closure::Closure::<dyn FnMut(web_sys::MessageEvent)>::new(move |event: web_sys::MessageEvent| {
        if event.origin() != origin { return; }
        let Some(win) = web_sys::window() else { return };
        let Ok(Some(parent)) = win.parent() else { return };
        let source = js_sys::Reflect::get(event.as_ref(), &"source".into()).unwrap_or_default();
        let from_parent = source == wasm_bindgen::JsValue::from(parent);
        let from_self = source == wasm_bindgen::JsValue::from(win);
        let payload = event.data();
        let val = |key: &str| js_sys::Reflect::get(&payload, &key.into()).ok().and_then(|v| v.as_string()).unwrap_or_default();
        if !from_parent && !(from_self && val("id").starts_with("inline-") && matches!(val("type").as_str(), "tahoe-scripture-parse" | "tahoe-scripture-add")) { return; }
        match val("type").as_str() {
            "tahoe-deckcraft-cloud-open" => {
                let (name, data, id) = (val("name"), val("data"), val("id"));
                if name.len() > 200 || data.len() > 60_000_000 || data.is_empty() || id.len() > 90 { return; }
                let ext = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
                if ext != "deckcraft" && ext != "pptx" { return; }
                CLOUD_OPEN_PENDING.with(|q| q.borrow_mut().push((name, data, id)));
            }
            "tahoe-desktop-recent-list" => {
                let data=val("data");
                if data.len() <= 100_000 { DESKTOP_RECENT_PENDING.with(|q| q.borrow_mut().push(data)); }
            }
            "tahoe-deckcraft-cloud-list" => {
                let data = val("data");
                if data.len() <= 2_000_000 {
                    CLOUD_LIST_PENDING.with(|q| q.borrow_mut().push(data));
                }
            }
            "tahoe-deckcraft-cloud-name" => {
                if let Ok(uid) = val("uid").parse::<u64>() {
                    let name = val("name");
                    if !name.trim().is_empty() && name.chars().count() <= 100 {
                        CLOUD_NAME_PENDING.with(|q| q.borrow_mut().push((uid, name, val("force") == "1")));
                    }
                }
            }
            "tahoe-deckcraft-save-as" => {
                DESKTOP_SAVE_AS_PENDING.with(|p| *p.borrow_mut() = true);
            }
            "tahoe-deckcraft-cloud-export" => {
                if let Ok(uid) = val("uid").parse::<u64>() {
                    let name = val("name");
                    let format = val("format");
                    if matches!(format.as_str(), "pptx" | "deckcraft" | "pdf" | "png" | "jpg" | "png-all" | "jpg-all") && !name.trim().is_empty() && name.chars().count() <= 140 {
                        CLOUD_EXPORT_PENDING.with(|q| q.borrow_mut().push((uid, name, format)));
                    }
                }
            }
            "tahoe-deckcraft-live-editor" => {
                let action = val("action");
                match action.as_str() {
                    "snapshot" => LIVE_SNAPSHOT_PENDING.with(|p| *p.borrow_mut() = true),
                    "save" => LIVE_SAVE_PENDING.with(|p| *p.borrow_mut() = true),
                    "flushsave" => LIVE_FLUSH_PENDING.with(|p| *p.borrow_mut() = true),
                    "flush" => LIVE_FORCE_PENDING.with(|p| *p.borrow_mut() = true),
                    "load" | "update" => {
                        let (name, data) = (val("name"), val("data"));
                        let index = val("index").parse::<usize>().unwrap_or(0);
                        if !name.is_empty() && name.len() <= 180 && !data.is_empty()
                            && data.len() <= 80_000_000 && index < 20_000 {
                            if action == "load" {
                                LIVE_LOAD_PENDING.with(|q| q.borrow_mut().push((name, data, index)));
                            } else {
                                LIVE_UPDATE_PENDING.with(|q| q.borrow_mut().push((name, data, index)));
                            }
                        }
                    }
                    _ => {}
                }
            }
            "tahoe-deckcraft-detach" => {
                let action = val("action");
                if matches!(action.as_str(), "detach" | "end") { DETACH_PENDING.with(|q| q.borrow_mut().push(action)); }
            }
            "tahoe-scripture-enabled" => {
                SCRIPTURE_ENABLED.with(|p| *p.borrow_mut() = Some(val("enabled") == "1"));
            }
            "tahoe-scripture-parse" => {
                let (id, text) = (val("id"), val("text"));
                if !id.is_empty() && id.len() <= 100 && text.len() <= 24000 {
                    SCRIPTURE_PARSE_PENDING.with(|q| q.borrow_mut().push((id, text)));
                }
            }
            "tahoe-scripture-add" => {
                let (id, refs) = (val("id"), val("refs"));
                if !id.is_empty() && id.len() <= 100 && !refs.is_empty() && refs.len() <= 5000 {
                    SCRIPTURE_PENDING.with(|q| q.borrow_mut().push((id, refs, val("show") == "1")));
                }
            }
            "tahoe-deckcraft-smart-request" => {
                let data = val("data");
                if !data.is_empty() && data.len() <= 500_000 { REMOTE_SMART_PENDING.with(|q| q.borrow_mut().push(data)); }
            }
            "tahoe-deckcraft-smart-result" => {
                let data = val("data");
                if data.len() <= 4000 { REMOTE_SMART_RESULT.with(|q| *q.borrow_mut() = Some(data)); }
            }
            "tahoe-deckcraft-audience-export" => {
                AUDIENCE_EXPORT_PENDING.with(|p| *p.borrow_mut() = true);
            }
            "tahoe-deckcraft-audience-load" => {
                let (name, data) = (val("name"), val("data"));
                let index = val("index").parse::<usize>().unwrap_or(0);
                if !name.is_empty() && name.len() <= 180 && data.len() <= 80_000_000 && !data.is_empty() {
                    AUDIENCE_LOAD_PENDING.with(|q| q.borrow_mut().push((name, data, index)));
                }
            }
            "tahoe-deckcraft-audience-state" | "tahoe-deckcraft-presenter-control" => {
                let index = val("index").parse::<usize>().unwrap_or(0);
                let blank = val("blank");
                if index < 20_000 && matches!(blank.as_str(), "" | "black" | "white" | "end") {
                    AUDIENCE_REMOTE_PENDING.with(|q| q.borrow_mut().push((index, blank)));
                }
            }
            _ => {}
        }
    });
    let _ = window.add_event_listener_with_callback("message", callback.as_ref().unchecked_ref());
    callback.forget();
}




// Font events use the same-origin window protocol. Browser imports are supplied
// by the in-app IndexedDB Font Manager; desktop bytes come from Electron's
// read-only OS-font registry catalog, never a caller-provided file path.

fn request_selected_desktop_font(family:&str){
    // These faces are already present in the UI atlas; no installed-font lookup.
    if matches!(family, "Default" | "Inter" | "") { return; }
    if family=="Windows System" {
        for name in ["Segoe UI", "Segoe UI Variable", "Arial"] {
            request_selected_desktop_font(name);
        }
        return;
    }
    if family=="macOS System" {
        for name in ["SF Pro Text", ".AppleSystemUIFont", "Helvetica Neue"] {
            request_selected_desktop_font(name);
        }
        return;
    }
    if let Some(window)=web_sys::window(){
        for action in ["tahoeBundledFontRequest","tahoeFontRequest"] {
            if let Ok(v)=js_sys::Reflect::get(window.as_ref(),&action.into()){
                if let Ok(f)=v.dyn_into::<js_sys::Function>(){
                    let _=f.call1(&wasm_bindgen::JsValue::NULL,&family.into());
                }
            }
        }
    }
}

fn install_tahoe_font_receiver() {
    let Some(win)=web_sys::window() else{return};
    let origin=win.location().origin().unwrap_or_default();
    let callback=wasm_bindgen::closure::Closure::<dyn FnMut(web_sys::MessageEvent)>::new(
        move |event:web_sys::MessageEvent|{
            if event.origin()!=origin{return;}
            let Some(win)=web_sys::window() else{return};
            let kind=js_sys::Reflect::get(&event.data(),&"type".into())
                .ok().and_then(|x|x.as_string()).unwrap_or_default();
            let source=event.source().map(wasm_bindgen::JsValue::from);
            let same_window=source==Some(wasm_bindgen::JsValue::from(win.clone()));
            let from_parent=win.parent().ok().flatten().is_some_and(|parent|
                source==Some(wasm_bindgen::JsValue::from(parent)));
            if !same_window&&!from_parent{return;}
            let data=event.data();
            let db=deckcraft_fonts::FontDb::global();
            match kind.as_str(){
                "tahoe-font-catalog" if from_parent=>{
                    let raw=js_sys::Reflect::get(&data,&"families".into()).unwrap_or_default();
                    if !js_sys::Array::is_array(&raw){return;}
                    let values=js_sys::Array::from(&raw);
                    if values.length()>4000{return;}
                    let families=values.iter().filter_map(|x|x.as_string()).collect();
                    db.set_desktop_families(families);
                    // The saved font can arrive before the OS font catalog on startup.
                    // Retry its load after the catalog becomes available; never reset the choice.
                    DESKTOP_UI_FONT_CATALOG_REFRESH.with(|flag| *flag.borrow_mut()=true);
                    FONT_REPAINT_CONTEXT.with(|slot| {
                        if let Some(ctx)=slot.borrow().as_ref(){ctx.request_repaint();}
                    });
                }
                "tahoe-ui-font-restore" if from_parent=>{
                    let name=js_sys::Reflect::get(&data,&"family".into())
                        .ok().and_then(|v|v.as_string()).unwrap_or_default();
                    if !name.is_empty() && name.len()<=160 && !name.chars().any(|c| matches!(c, '/' | '\\' | '\0')) {
                        DESKTOP_UI_FONT_PENDING.with(|p| *p.borrow_mut()=Some(name));
                        FONT_REPAINT_CONTEXT.with(|slot| {
                            if let Some(ctx)=slot.borrow().as_ref(){ctx.request_repaint();}
                        });
                    }
                }
                "tahoe-ui-font-saved" if from_parent=>{
                    let family=js_sys::Reflect::get(&data,&"family".into()).ok()
                        .and_then(|v|v.as_string()).unwrap_or_default();
                    let saved=js_sys::Reflect::get(&data,&"success".into()).ok()
                        .and_then(|v|v.as_bool()).unwrap_or(false);
                    if !family.is_empty() && family.len()<=160 {
                        DESKTOP_UI_FONT_SAVE_RESULT.with(|slot| *slot.borrow_mut()=Some((family,saved)));
                        FONT_REPAINT_CONTEXT.with(|slot| {
                            if let Some(ctx)=slot.borrow().as_ref(){ctx.request_repaint();}
                        });
                    }
                }
                "tahoe-font-bundled" if same_window=>{
                    let name=js_sys::Reflect::get(&data,&"family".into()).ok()
                        .and_then(|x|x.as_string()).unwrap_or_default();
                    if !name.trim().is_empty()&&name.len()<=160 {
                        wasm_bindgen_futures::spawn_local(async move {
                            load_requested_tahoe_font(&name).await;
                        });
                    }
                }
                "tahoe-font-data"=>{
                    if !(same_window||from_parent){return;}
                    let name=js_sys::Reflect::get(&data,&"name".into())
                        .ok().and_then(|x|x.as_string()).unwrap_or_default();
                    if name.len()>250{return;}
                    let raw=js_sys::Reflect::get(&data,&"bytes".into()).unwrap_or_default();
                    if !raw.is_instance_of::<js_sys::Uint8Array>(){return;}
                    let bytes=js_sys::Uint8Array::new(&raw);
                    if bytes.length()<100||bytes.length()>45*1024*1024{return;}
                    let before=db.families();
                    if db.add_font(bytes.to_vec())==0{return;}
                    DESKTOP_UI_FONT_REINSTALL.with(|p| *p.borrow_mut()=true);
                    FONT_REPAINT_CONTEXT.with(|slot| {
                        if let Some(ctx)=slot.borrow().as_ref(){ctx.request_repaint();}
                    });
                    let after=db.families();
                    let imported=js_sys::Reflect::get(&data,&"source".into()).ok()
                        .and_then(|x|x.as_string()).as_deref()==Some("imported");
                    if imported {
                        for family in after {
                            if !before.iter().any(|x|x.eq_ignore_ascii_case(&family)){
                                db.mark_imported(&family);
                            }
                        }
                    }
                }
                _=>{}
            }
        });
    let _=win.add_event_listener_with_callback("message",callback.as_ref().unchecked_ref());
    callback.forget();
}
fn post_desktop_ui_font_choice(family:&str){
    let Some(win)=web_sys::window() else{return};
    let Ok(Some(parent))=win.parent() else{return};
    let origin=win.location().origin().unwrap_or_default();
    let data=js_sys::Object::new();
    let _=js_sys::Reflect::set(&data,&"type".into(),&"tahoe-ui-font-preference".into());
    let _=js_sys::Reflect::set(&data,&"family".into(),&family.into());
    let _=parent.post_message(&data,&origin);
}
fn announce_tahoe_font_ready(){
    let Some(win)=web_sys::window() else{return};
    let origin=win.location().origin().unwrap_or_default();
    let data=js_sys::Object::new();
    let _=js_sys::Reflect::set(&data,&"type".into(),&"tahoe-font-ready".into());
    let _=win.post_message(&data,&origin);
    if let Ok(Some(parent))=win.parent(){
        if wasm_bindgen::JsValue::from(parent.clone())!=wasm_bindgen::JsValue::from(win){
            let _=parent.post_message(&data,&origin);
        }
    }
}

pub fn start() {
    eframe::WebLogger::init(log::LevelFilter::Info).ok();
    wasm_bindgen_futures::spawn_local(async {
        let Some(document) = web_sys::window().and_then(|w| w.document()) else {
            log::error!("no document");
            return;
        };
        let Some(canvas) = document.get_element_by_id(CANVAS_ID).and_then(|e| e.dyn_into::<web_sys::HtmlCanvasElement>().ok()) else {
            log::error!("missing <canvas id=\"{CANVAS_ID}\">");
            return;
        };
        // Load real OpenType/TrueType Khmer faces before the editor initializes.
        // Both the slide renderer and egui's widget glyph fallback need them.
        let khmer_face = load_tahoe_fonts().await;
        // Tahoe shares one font manifest with the editor. Register every Khmer face
        // in egui as well as FontDb, so UI text and generated slides use the same fonts.
        let db = deckcraft_fonts::FontDb::global();
        let khmer_ui_faces: Vec<_> = db.families().into_iter()
            .flat_map(|family| db.styles(&family).into_iter().map(move |style| (family.clone(), style)))
            .map(|(family, style)| db.face(&family, &style))
            .filter(|face| face.covers('ក') && !face.is_color() && face.data().len() < (20 << 20))
            .collect();
        let default_khmer_family = khmer_face.as_ref().map(|f| f.family.clone())
            .unwrap_or_else(|| "SONYHEAD5".to_owned());

        install_cloud_open_receiver();
        install_tahoe_font_receiver();
        // Tahoe web build uses eframe's native Glow/WebGL2 renderer.
        // This avoids the wgpu/WebGPU initialization path, which can stall inside embedded app windows.
        let mut options = eframe::WebOptions::default();
        options.renderer = eframe::Renderer::Glow;
        options.webgl_context_option = eframe::WebGlContextOption::WebGl2;
        let result = eframe::WebRunner::new()
            .start(
                canvas,
                options,
                Box::new(move |cc| {
                    log::info!("deckcraft-web {}: Glow/WebGL2 renderer", env!("CARGO_PKG_VERSION"));
                    FONT_REPAINT_CONTEXT.with(|slot| *slot.borrow_mut() = Some(cc.egui_ctx.clone()));
                    let inbox: Inbox = Inbox::default();
                    let mut app = SlideApp::new(Session::new(), services(inbox.clone(), cc.egui_ctx.clone()));
                    // egui/epaint has a separate font atlas from DeckCraft's document font database.
                    // Install the Khmer face in both, or dialogs/edit boxes still show tofu squares.
                    app.ui_fonts.faces.extend(khmer_ui_faces.iter().cloned());
                    let q = query();
                    let desktop_theme = q.split('&').any(|p| p=="desktop=1");
                    let dark = if desktop_theme { q.split('&').any(|p| p=="theme=dark") } else { web_sys::window().and_then(|w| w.local_storage().ok().flatten()).and_then(|s| s.get_item("powerslidesuper-ui-theme").ok().flatten()).as_deref()==Some("dark") };
                    let _ = app.run("view.dark", json!({"on":dark}));
                    let tahoe84_web = !desktop_theme && q.trim_start_matches('?').split('&').any(|p| p=="tahoe84=1");
                    app.ui.desktop_ui_fonts=q.contains("macui=1") || q.contains("winui=1") || tahoe84_web;
                    if !q.contains("audience=1") && !q.contains("presenter=1") && !q.contains("liveeditor=1") {
                        let saved = if tahoe84_web {
                            web_sys::window().and_then(|w| w.local_storage().ok().flatten())
                                .and_then(|s| s.get_item("powerslidesuper-interface-font-v1").ok().flatten())
                                .filter(|s| !s.trim().is_empty() && s.len()<=160 && !s.chars().any(|c| matches!(c, '/' | '\\' | '\0')))
                                .filter(|s| s!="Default")
                                .unwrap_or_else(|| "Inter".into())
                        } else { "Inter".into() };
                        app.ui.interface_font=saved.clone();
                        app.ui.saved_interface_font=saved;
                    }
                    app.ui.windows_ui_fonts=q.contains("winui=1");
                    if !q.contains("blank") {
                        if let Err(e) = deckcraft_engine::sample::open_sample(&mut app.session) {
                            log::error!("sample deck: {e}");
                        }
                    } else if let Err(e) = app.run("file.new", serde_json::json!({})) {
                        log::error!("new presentation: {e}");
                    } else {
                        // Reserve the actual first slide as hidden, editable Smart Generate input.
                        // Human numbering begins with 0 for this slide; generated slides start at 1.
                        if let Err(e) = app.run("slide.rename", json!({"index":0,"name":"✦ Smart Generate Input"})) {
                            log::warn!("Source slide rename: {e}");
                        }
                        if let Err(e) = app.run("slide.hide", json!({"index":0,"hidden":true})) {
                            log::warn!("Source slide hide: {e}");
                        }
                    }
                    // Preserve Tahoe83’s new-presentation default across web and desktop.
                    if !q.contains("blank") { app.set_new_presentation_khmer_font(); }
                    if q.contains("show") {
                        app.start_show(0, false);
                    }
                    // The operator keeps Presenter View in the Tahoe editor;
                    // the separate ?audience=1 renderer never opens presenter controls.
                    app.ui.presenter_view = !q.contains("audience=1");
                    let mut smart = SmartGenerator::default();
                    smart.font_family = if db.has_family(BIBLE_DEFAULT_FONT) { BIBLE_DEFAULT_FONT.to_owned() } else { default_khmer_family.clone() };
                    smart.remote_add = q.contains("presenter=1");
                    let mut bible = BibleGenerator::default();
                    let song = SongGenerator::default();
                    let song_tools = SongTools::default();
                    bible.font_family = if db.has_family(BIBLE_DEFAULT_FONT) { BIBLE_DEFAULT_FONT.to_owned() } else { default_khmer_family.clone() };
                    Ok(Box::new(WebShell { app, inbox, smart, bible, song, song_tools, typography: TypographyPanel::default(), presenting: false,
                        last_interface_font: "Default".into(),
                        last_dark: dark,
                        desktop_theme,
                        cloud_seen_docs: std::collections::HashSet::new(),
                        audience_mode: q.contains("audience=1"),
                        presenter_popup: q.contains("presenter=1"),
                        detached_uid: None,
                        detached_revision: None,
                        detached_send_due: 0.0,
                        scripture_enabled: q.contains("super=1"),
                        scripture_smart: SmartGenerator::default(),
                        scripture_id: String::new(),
                        scripture_show: false,
                        scripture_first: 0,
                        remote_smart: SmartGenerator::default(),
                        audience_ready_sent: false,
                        last_show_state: String::new(),
                        live_mode: q.contains("liveeditor=1"),
                        live_ready_sent: false,
                        live_loaded: false,
                        live_revision: 0,
                        live_send_due: 0.0 }))
                }),
            )
            .await;
        // Load the optional Khmer OS pack only after the editor has mounted.
        // The first paint must never wait for 40 font network requests.
        if result.is_ok() {
            announce_tahoe_font_ready();
            wasm_bindgen_futures::spawn_local(async { load_remaining_tahoe_fonts().await; });
        }
        if let Some(el) = document.get_element_by_id(LOADING_ID) {
            match result {
                Ok(()) => el.remove(),
                Err(e) => el.set_inner_html(&format!("<p>PowerSlidePro failed to start: {e:?}</p><p>A browser with WebGPU or WebGL2 is required.</p>")),
            }
        }
    });
}

fn query() -> String {
    web_sys::window().and_then(|w| w.location().search().ok()).unwrap_or_default()
}

/// Wraps the app to read dropped files asynchronously (browsers can't read them synchronously)
/// and feed them through the inbox.
struct WebShell {
    app: SlideApp,
    inbox: Inbox,
    smart: SmartGenerator,
    bible: BibleGenerator,
    song: SongGenerator,
    song_tools: SongTools,
    typography: TypographyPanel,
    presenting: bool,
    last_interface_font: String,
    last_dark: bool,
    desktop_theme: bool,
    cloud_seen_docs: std::collections::HashSet<u64>,
    audience_mode: bool,
    presenter_popup: bool,
    detached_uid: Option<u64>,
    detached_revision: Option<u64>,
    detached_send_due: f64,
    scripture_enabled: bool,
    scripture_smart: SmartGenerator,
    scripture_id: String,
    scripture_show: bool,
    scripture_first: usize,
    remote_smart: SmartGenerator,
    audience_ready_sent: bool,
    last_show_state: String,
    live_mode: bool,
    live_ready_sent: bool,
    live_loaded: bool,
    live_revision: u64,
    live_send_due: f64,
}

impl eframe::App for WebShell {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.app.ui.desktop_ui_fonts {
            DESKTOP_UI_FONT_PENDING.with(|p| {
                if let Some(name)=p.borrow_mut().take(){
                    // Bootstrap the persisted default without writing it back to disk.
                    let name=if name=="Default" { "Inter".to_owned() } else { name };
                    self.app.ui.saved_interface_font=name.clone();
                    self.app.ui.interface_font=name.clone();
                    self.last_interface_font=name.clone();
                    self.app.ui.interface_font_save_message=None;
                    self.app.refresh_interface_fonts();
                    request_selected_desktop_font(&name);
                }
            });
            DESKTOP_UI_FONT_SAVE_RESULT.with(|p| {
                if let Some((name, saved))=p.borrow_mut().take(){
                    if saved {
                        self.app.ui.saved_interface_font=name;
                        self.app.ui.interface_font_save_message=Some("Saved. This font will be used on restart.".into());
                    } else {
                        self.app.ui.interface_font_save_message=Some("Could not save this font. Try again.".into());
                    }
                }
            });
            DESKTOP_UI_FONT_CATALOG_REFRESH.with(|flag| {
                if std::mem::replace(&mut *flag.borrow_mut(),false){
                    request_selected_desktop_font(&self.app.ui.interface_font);
                }
            });
            if self.app.ui.interface_font != self.last_interface_font {
                // A selection previews the face but never silently changes the default.
                self.last_interface_font=self.app.ui.interface_font.clone();
                request_selected_desktop_font(&self.last_interface_font);
            }
            if let Some(name)=self.app.ui.interface_font_save_request.take(){
                if self.desktop_theme {
                    post_desktop_ui_font_choice(&name);
                } else {
                    let saved=web_sys::window().and_then(|w|w.local_storage().ok().flatten())
                        .is_some_and(|s|s.set_item("powerslidesuper-interface-font-v1",&name).is_ok());
                    if saved {
                        self.app.ui.saved_interface_font=name;
                        self.app.ui.interface_font_save_message=Some("Saved. This font will be used on restart.".into());
                    } else {
                        self.app.ui.interface_font_save_message=Some("Could not save this font. Try again.".into());
                    }
                }
            }
            DESKTOP_UI_FONT_REINSTALL.with(|p|{
                if std::mem::replace(&mut *p.borrow_mut(),false){
                    self.app.refresh_interface_fonts();
                }
            });
        }
        if (self.audience_mode || self.presenter_popup) && !self.audience_ready_sent {
            post_parent_presentation("ready", "", 0, "");
            self.audience_ready_sent = true;
        }
        if self.live_mode && !self.live_ready_sent {
            post_parent_live("ready", "", "", 0);
            self.live_ready_sent = true;
        }
        DETACH_PENDING.with(|q| {
            for action in std::mem::take(&mut *q.borrow_mut()) {
                if self.audience_mode || self.presenter_popup || self.live_mode { continue; }
                if action == "detach" && self.app.show.is_some() && self.detached_uid.is_none() {
                    if let Some(d) = self.app.session.active() {
                        self.detached_uid = Some(d.uid);
                        self.detached_revision = None;
                        self.detached_send_due = js_sys::Date::now() + 200.0;
                        self.app.show = None;
                        self.last_show_state = "off".into();
                        post_parent_presentation("detached", "", 0, "");
                    }
                } else if action == "end" {
                    self.detached_uid = None;
                    self.detached_revision = None;
                    self.detached_send_due = 0.0;
                    self.remote_smart = SmartGenerator::default();
                    self.app.show = None;
                }
            }
        });
        if self.detached_uid.is_some() && self.app.session.active().map(|d| d.uid) != self.detached_uid {
            self.detached_uid = None;
            self.detached_revision = None;
            self.detached_send_due = 0.0;
            self.remote_smart = SmartGenerator::default();
            post_parent_presentation("end", "", 0, "");
        }
        SCRIPTURE_ENABLED.with(|p| { if let Some(enabled) = p.borrow_mut().take() { self.scripture_enabled = enabled; } });
        SCRIPTURE_PARSE_PENDING.with(|q| {
            for (id, text) in std::mem::take(&mut *q.borrow_mut()) {
                if self.scripture_enabled && !self.audience_mode && !self.presenter_popup && !self.live_mode {
                    let plan = if id.starts_with("q-") { scripture_suggestions(&text) } else { scripture_address_plan(&text) };
                    post_scripture_parse(&id, &plan);
                }
            }
        });
        SCRIPTURE_PENDING.with(|q| {
            for (id, refs, show_now) in std::mem::take(&mut *q.borrow_mut()) {
                if !self.scripture_enabled || self.audience_mode || self.presenter_popup || self.live_mode || self.scripture_smart.running || self.smart.running || self.remote_smart.running {
                    post_scripture_result(&id, "Presentation unavailable or another generation is running.");
                    continue;
                }
                // Only exact canonical book IDs and numeric verse references are accepted.
                let valid = refs.lines().all(|line| {
                    let Some(reference) = parse_smart_bible_ref(line) else { return false; };
                    line.starts_with(&format!("{} ", reference.book_id)) && reference.chapter > 0
                        && reference.verse_start > 0 && reference.verse_start <= reference.verse_end
                });
                if !valid { post_scripture_result(&id, "Invalid Scripture reference."); continue; }
                self.scripture_smart = SmartGenerator::default();
                self.scripture_smart.input = refs;
                request_selected_desktop_font(&self.scripture_smart.font_family);
                self.scripture_id = id;
                self.scripture_show = show_now;
                self.scripture_first = self.app.session.active().map(|d| d.doc.slides.len()).unwrap_or(0);
                self.scripture_smart.request(ctx, &self.app, false, true);
                if !self.scripture_smart.running {
                    post_scripture_result(&self.scripture_id, &self.scripture_smart.status);
                    self.scripture_id.clear();
                }
            }
        });
        if self.scripture_smart.running {
            if self.scripture_show && (self.scripture_id.starts_with("inline-") || self.scripture_id.starts_with("bible-present-")) {
                let pending = self.scripture_smart.pending.borrow_mut().take();
                if let Some(result) = pending {
                    self.scripture_smart.running = false;
                    let preview = result.and_then(|(_, _, uid, source, font, number_style, slides)| {
                        if !self.app.session.active().is_some_and(|d| d.uid == uid) {
                            return Err("Presentation changed; preview cancelled.".into());
                        }
                        let mut temp = SlideApp::new(Session::new(), Services::default());
                        temp.run("file.new", json!({}))?;
                        temp.run("slide.hide", json!({"index":0,"hidden":true}))?;
                        apply_smart_slides(&mut temp, &slides, false, true, &source, &font, number_style)?;
                        let v = temp.run("file.saveBytes", json!({"format":"deckcraft"}))?;
                        let data = v.get("data").and_then(serde_json::Value::as_str).ok_or("Preview serialization failed")?;
                        post_parent_presentation("scripture-preview", data, 1, "Scripture.deckcraft");
                        Ok(())
                    });
                    let status = match preview { Ok(()) => "Showing Scripture".to_string(), Err(e) => e };
                    post_scripture_result(&self.scripture_id, &status);
                    self.scripture_id.clear();
                    self.scripture_show = false;
                }
            } else {
                self.scripture_smart.poll(ctx, &mut self.app);
            }
            if !self.scripture_smart.running && !self.scripture_id.is_empty() {
                if self.scripture_show && self.scripture_smart.status.starts_with("Added ") {
                    let index = self.scripture_first;
                    if let Some(doc) = self.app.session.active().filter(|d| index < d.doc.slides.len()).map(|d| d.doc.clone()) {
                        let _ = self.app.run("slide.go", json!({"index":index}));
                        if let Some(show) = self.app.show.as_mut() {
                            let now = ctx.input(|i| i.time);
                            show.remote_goto(&doc, index, now);
                            show.remote_blank("");
                        } else if self.detached_uid.is_none() {
                            self.app.close_backstage();
                            self.app.start_show(index, false);
                        }
                        let name = self.app.session.active().map(|d| format!("{}.deckcraft", d.title())).unwrap_or_else(|| "Presentation.deckcraft".into());
                        if let Ok(v) = self.app.run("file.saveBytes", json!({"format":"deckcraft"})) {
                            if let Some(data) = v.get("data").and_then(serde_json::Value::as_str) {
                                post_parent_presentation("scripture-now", data, index, &name);
                            }
                        }
                    }
                }
                self.scripture_show = false;
                post_scripture_result(&self.scripture_id, &self.scripture_smart.status);
                self.scripture_id.clear();
            }
        }
        REMOTE_SMART_PENDING.with(|q| {
            for data in std::mem::take(&mut *q.borrow_mut()) {
                if self.detached_uid.is_none() || self.remote_smart.running {
                    post_parent_live("smart-result", "Presentation unavailable or Add Bible is already running.", "", 0);
                    continue;
                }
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(&data) {
                    self.remote_smart.input = v.get("input").and_then(|v| v.as_str()).unwrap_or("").to_owned();
                    self.remote_smart.font_family = v.get("font").and_then(|v| v.as_str()).unwrap_or(BIBLE_DEFAULT_FONT).chars().take(160).collect();
                    request_selected_desktop_font(&self.remote_smart.font_family);
                    self.remote_smart.number_style = match v.get("number").and_then(|v| v.as_str()) { Some("English") => VerseNumberStyle::English, Some("Bible source") => VerseNumberStyle::Source, _ => VerseNumberStyle::Khmer };
                    self.remote_smart.request(ctx, &self.app, false, true);
                    if !self.remote_smart.running { post_parent_live("smart-result", &self.remote_smart.status, "", 0); }
                }
            }
        });
        if self.remote_smart.running {
            self.remote_smart.poll(ctx, &mut self.app);
            if !self.remote_smart.running { post_parent_live("smart-result", &self.remote_smart.status, "", 0); }
        }
        if self.presenter_popup {
            REMOTE_SMART_RESULT.with(|q| { if let Some(status) = q.borrow_mut().take() { self.smart.status = status; self.smart.running = false; } });
        }
        LIVE_LOAD_PENDING.with(|q| {
            for (name, data, index) in std::mem::take(&mut *q.borrow_mut()) {
                if !self.live_mode { continue; }
                match self.app.run("file.openBytes", json!({"name":name,"data":data})) {
                    Ok(_) => {
                        let from = self.app.session.active().map(|d| index.min(d.doc.slides.len().saturating_sub(1))).unwrap_or(0);
                        let _ = self.app.run("slide.go", json!({"index": from}));
                        self.app.close_backstage();
                        self.live_loaded = true;
                        self.live_revision = self.app.session.active().map(|d| d.revision).unwrap_or(0);
                        self.live_send_due = 0.0;
                        post_parent_live("loaded", "", "", from);
                    }
                    Err(e) => post_parent_live("error", &e.to_string(), "", index),
                }
            }
        });
        LIVE_UPDATE_PENDING.with(|q| {
            for (name, data, _) in std::mem::take(&mut *q.borrow_mut()) {
                if self.live_mode || self.presenter_popup || self.detached_uid.is_some() || self.app.session.active().is_none() { continue; }
                let result = deckcraft_engine::cmd::base64_decode(&data)
                    .ok_or_else(|| "Invalid live-editor document encoding".to_owned())
                    .and_then(|bytes| deckcraft_engine::cmd::file::open_presentation(&name, &bytes)
                        .map_err(|e| e.to_string()));
                match result {
                    Ok(doc) if !doc.slides.is_empty() => {
                        // Swap only the active document: preserve its UID, save destination,
                        // presenter timer/slide and existing Cloudinary data.
                        let (index, doc_arc) = {
                            let st = self.app.session.active_mut().expect("checked active");
                            st.doc = std::sync::Arc::new(doc);
                            st.revision = st.revision.saturating_add(1);
                            st.title = name.trim_end_matches(".deckcraft").to_string();
                            st.selection.slide = st.selection.slide.min(st.doc.slides.len() - 1);
                            (self.app.show.as_ref().map(|s| s.state.slide).unwrap_or(st.selection.slide), st.doc.clone())
                        };
                        if let Some(show) = self.app.show.as_mut() {
                            show.invalidate_live_edit(&doc_arc, ctx.input(|i| i.time));
                        }
                        // Audience gets the updated *editable* model and keeps its slide.
                        post_parent_presentation("data", &data, index, &name);
                        post_parent_live("applied", "", "", index);
                    }
                    Ok(_) => post_parent_live("error", "The edited document has no slides.", "", 0),
                    Err(e) => post_parent_live("error", &e, "", 0),
                }
            }
        });
        LIVE_SNAPSHOT_PENDING.with(|p| {
            if std::mem::replace(&mut *p.borrow_mut(), false) {
                if !self.live_mode {
                    if let Some(st) = self.app.session.active() {
                        let name = format!("{}.deckcraft", st.title());
                        let index = self.app.show.as_ref().map(|s| s.state.slide).unwrap_or(st.selection.slide);
                        match self.app.run("file.saveBytes", json!({"format":"deckcraft"})) {
                            Ok(v) => if let Some(data) = v.get("data").and_then(serde_json::Value::as_str) {
                                post_parent_live("snapshot", data, &name, index);
                            },
                            Err(e) => post_parent_live("error", &e.to_string(), "", 0),
                        }
                    }
                }
            }
        });
        LIVE_FORCE_PENDING.with(|p| {
            if std::mem::replace(&mut *p.borrow_mut(), false) && self.live_mode && self.live_loaded {
                self.live_send_due = 0.0;
                self.send_live_edit("change");
            }
        });
        LIVE_FLUSH_PENDING.with(|p| {
            if std::mem::replace(&mut *p.borrow_mut(), false) && self.live_mode && self.live_loaded {
                self.live_send_due = 0.0;
                self.send_live_edit("save");
            }
        });
        LIVE_SAVE_PENDING.with(|p| {
            if std::mem::replace(&mut *p.borrow_mut(), false) && !self.live_mode {
                if let Some(st) = self.app.session.active() {
                    post_parent_cloud_v93("saveIntent", &st.title(), "deckcraft", st.uid, None);
                }
            }
        });
        AUDIENCE_LOAD_PENDING.with(|q| {
            for (name, data, index) in std::mem::take(&mut *q.borrow_mut()) {
                if (self.audience_mode || self.presenter_popup) && self.app.show.is_some() {
                    // Live slide changes must NOT end or restart the audience show:
                    // replace its in-memory model and invalidate only render caches.
                    let updated = deckcraft_engine::cmd::base64_decode(&data)
                        .ok_or_else(|| "Invalid audience document encoding".to_string())
                        .and_then(|bytes| deckcraft_engine::cmd::file::open_presentation(&name, &bytes)
                            .map_err(|e| e.to_string()));
                    match updated {
                        Ok(doc) if !doc.slides.is_empty() => {
                            let model = std::sync::Arc::new(doc);
                            if let Some(st) = self.app.session.active_mut() {
                                st.doc = model.clone();
                                st.revision = st.revision.saturating_add(1);
                            }
                            if let Some(show) = self.app.show.as_mut() {
                                let now = ctx.input(|i| i.time);
                                show.invalidate_live_edit(&model, now);
                                show.remote_goto(&model, index.min(model.slides.len() - 1), now);
                            }
                            post_parent_presentation("loaded", "", index, "");
                        }
                        Ok(_) => post_parent_presentation("error", "Empty presentation", index, ""),
                        Err(e) => post_parent_presentation("error", &e, index, ""),
                    }
                } else {
                    self.app.show = None;
                    self.app.ui.presenter_view = self.presenter_popup;
                    match self.app.run("file.openBytes", json!({"name":name,"data":data})) {
                        Ok(_) => {
                            let from = self.app.session.active().map(|d| index.min(d.doc.slides.len().saturating_sub(1))).unwrap_or(0);
                            self.app.close_backstage();
                            self.app.start_show(from, false);
                            post_parent_presentation("loaded", "", from, "");
                        }
                        Err(e) => post_parent_presentation("error", &e.to_string(), index, ""),
                    }
                }
            }
        });
        AUDIENCE_REMOTE_PENDING.with(|q| {
            for (index, blank) in std::mem::take(&mut *q.borrow_mut()) {
                if blank == "end" {
                    self.app.show = None;
                    continue;
                }
                let doc = self.app.session.active().map(|d| d.doc.clone());
                if let (Some(show), Some(doc)) = (self.app.show.as_mut(), doc.as_ref()) {
                    let now = ctx.input(|i| i.time);
                    show.remote_goto(doc, index, now);
                    show.remote_blank(&blank);
                }
            }
        });
        AUDIENCE_EXPORT_PENDING.with(|p| {
            if std::mem::replace(&mut *p.borrow_mut(), false) {
                if let Some(doc) = self.app.session.active() {
                    let name = format!("{}.deckcraft", doc.title());
                    let index = self.app.show.as_ref().map(|s| s.state.slide).unwrap_or(doc.selection.slide);
                    match self.app.run("file.saveBytes", json!({"format":"deckcraft"})) {
                        Ok(v) => if let Some(data) = v.get("data").and_then(serde_json::Value::as_str) {
                            post_parent_presentation("data", data, index, &name);
                        },
                        Err(e) => post_parent_presentation("error", &e.to_string(), index, ""),
                    }
                }
            }
        });
        DESKTOP_RECENT_PENDING.with(|q| {
            if let Some(data)=std::mem::take(&mut *q.borrow_mut()).pop() {
                ctx.data_mut(|d| d.insert_temp(egui::Id::new("tahoe-desktop-recent-files"),data));
            }
        });
        CLOUD_LIST_PENDING.with(|q| {
            if let Some(data) = std::mem::take(&mut *q.borrow_mut()).pop() {
                ctx.data_mut(|d| d.insert_temp(egui::Id::new("tahoe-deckcraft-cloud-files"), data));
            }
        });
        CLOUD_NAME_PENDING.with(|q| {
            for (uid, name, force) in std::mem::take(&mut *q.borrow_mut()) {
                if let Some(doc) = self.app.session.active_mut()
                    && doc.uid == uid && doc.path.is_none() && (force || doc.title.starts_with("Presentation"))
                {
                    doc.title = name.clone();
                    let _ = self.app.run("file.properties", json!({"title":name}));
                }
            }
        });
        CLOUD_OPEN_PENDING.with(|queue| {
            for (name, data, file_id) in std::mem::take(&mut *queue.borrow_mut()) {
                match self.app.run("file.openBytes", json!({"name":name, "data":data})) {
                    Ok(_) => {
                        if let Some(d) = self.app.session.active() {
                            let uid = d.uid;
                            self.cloud_seen_docs.insert(uid);
                            post_parent_cloud_v93("opened", &file_id, "", uid, None);
                        }
                        self.app.close_backstage();
                        self.app.set_status("Cloud presentation opened");
                    }
                    Err(err) => self.app.set_status(&format!("Cloud open failed: {err}")),
                }
            }
        });
        CLOUD_EXPORT_PENDING.with(|queue| {
            for (uid, name, format) in std::mem::take(&mut *queue.borrow_mut()) {
                let Some(active) = self.app.session.active() else { continue };
                if active.uid != uid { continue; }
                // PPTX/PDF use the genuine engine encoder. Images use the actual
                // slide renderer. The native shell converts PNG bytes to JPEG.
                if matches!(format.as_str(), "png" | "jpg" | "png-all" | "jpg-all") {
                    let all = format.ends_with("-all");
                    let count = active.doc.slides.len();
                    if all && count > 500 {
                        post_parent_cloud_v93("saveError", "Too many slides (limit: 500)", &format, uid, None);
                        continue;
                    }
                    let indices: Vec<usize> = if all { (0..count).collect() }
                        else { vec![active.selection.slide] };
                    let mut failed = false;
                    for index in indices {
                        match self.app.run("file.render", json!({"slide":index,"scale":2.0})) {
                            Ok(v) => {
                                if let Some(png) = v.get("png").and_then(serde_json::Value::as_str) {
                                    let action = if all { "saveImageData" } else { "saveData" };
                                    let part_name = if all { index.to_string() } else { name.clone() };
                                    post_parent_cloud_v93(action, &part_name, &format, uid, Some(png));
                                } else {
                                    failed = true;
                                    post_parent_cloud_v93("saveError", "Slide render returned no image", &format, uid, None);
                                    break;
                                }
                            }
                            Err(e) => {
                                failed = true;
                                self.app.set_status(format!("Image export failed: {e}"));
                                post_parent_cloud_v93("saveError", &e.to_string(), &format, uid, None);
                                break;
                            }
                        }
                    }
                    if all && !failed {
                        post_parent_cloud_v93("saveImagesDone", &name, &format, uid, None);
                    }
                    continue;
                }
                match self.app.run("file.saveBytes", json!({"format":format})) {
                    Ok(v) => if let Some(data) = v.get("data").and_then(serde_json::Value::as_str) {
                        post_parent_cloud_v93("saveData", &name, &format, uid, Some(data));
                    },
                    Err(e) => {
                        self.app.set_status(format!("Save failed: {e}"));
                        post_parent_cloud_v93("saveError", &e.to_string(), &format, uid, None);
                    }
                }
            }
        });
        ctx.request_repaint_after(std::time::Duration::from_millis(160));
        let dropped = ctx.input_mut(|i| std::mem::take(&mut i.raw.dropped_files));
        for f in dropped {
            if quick_format::background_open(){
                let ctx=ctx.clone();
                wasm_bindgen_futures::spawn_local(async move{
                    let name=f.path().file_name().map(|n|n.to_string_lossy().to_string()).unwrap_or_else(||"background-image".into());
                    if let Ok(bytes)=f.bytes_async().await{quick_format::accept_drop(name,bytes,&ctx);}
                });
                continue;
            }
            // Capture the document and slide now. The bytes arrive later, after the user may
            // have switched slides.
            let id = self.app.begin_external_file("drop");
            let inbox = self.inbox.clone();
            let ctx = ctx.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let name = f.path().file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "dropped".into());
                match f.bytes_async().await {
                    Ok(bytes) => {
                        push_inbox(&inbox, InboxEvent::File(InboxFile { id, name, bytes }));
                        ctx.request_repaint();
                    }
                    Err(e) => {
                        log::error!("couldn't read dropped file {name}: {e}");
                        push_inbox(&inbox, InboxEvent::Cancelled { id });
                        ctx.request_repaint();
                    }
                }
            });
        }
        self.app.logic(ctx);
    }

    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw: &mut egui::RawInput) {
        self.app.raw_input_hook(raw);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // The presenter is painted below the modal; its navigation is locked while the dialog is open.
        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("tahoe-present-smart-open"), self.smart.open && self.app.show.is_some()));
        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("powerslidesuper-scripture-enabled"), self.scripture_enabled && !self.audience_mode && !self.presenter_popup && !self.live_mode));
        // Only the Tahoe84 browser host opts into unified window chrome.
        // The packaged desktop renderer and other hosts keep their existing title row.
        let tahoe84 = !self.desktop_theme && query().trim_start_matches('?').split('&').any(|p| p == "tahoe84=1");
        let web_super = tahoe84 && self.scripture_enabled && !self.audience_mode && !self.presenter_popup && !self.live_mode;
        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("tahoe84-super-toolbar"), web_super));
        if tahoe84 && !self.audience_mode && !self.presenter_popup && !self.live_mode {
            let ready_id = egui::Id::new("tahoe84-super-toolbar-ready");
            if !ui.ctx().data(|d| d.get_temp::<bool>(ready_id)).unwrap_or(false) {
                ui.ctx().data_mut(|d| d.insert_temp(ready_id, true));
                post_parent_window("super-toolbar-ready");
            }
        }
        // Initialize Search once per Super-mode entry; subsequent user toggles are respected.
        let quick_default = egui::Id::new("powerslidesuper-default-search-initialized");
        let quick_id = egui::Id::new("powerslidesuper-inline-search");
        let super_editor = self.scripture_enabled && !self.audience_mode && !self.presenter_popup && !self.live_mode;
        let initialized = ui.ctx().data(|d| d.get_temp::<bool>(quick_default)).unwrap_or(false);
        if super_editor && !initialized {
            ui.ctx().data_mut(|d| { d.insert_temp(quick_default, true); d.insert_temp(quick_id, true); });
            self.app.ui.notes = true;
        } else if !super_editor && initialized {
            ui.ctx().data_mut(|d| { d.insert_temp(quick_default, false); d.insert_temp(quick_id, false); });
        }
        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("pss-web-font-preferences"), !self.desktop_theme));
        let inline_rect = egui::Id::new("powerslidesuper-inline-rect");
        ui.ctx().data_mut(|d| d.remove::<egui::Rect>(inline_rect));
        quick_format::set_enabled(super_editor);
        if super_editor { quick_format::prepare(ui.ctx()); }
        self.app.ui(ui);
        let dark = self.app.ui.brightness == deckcraft_ui_egui::theme::Brightness::Dark;
        let rect = ui.ctx().data(|d| d.get_temp::<egui::Rect>(inline_rect));
        if dark != self.last_dark {
            self.last_dark = dark;
            let value = if dark { "dark" } else { "light" };
            if !self.audience_mode && !self.presenter_popup && !self.live_mode {
                if let Some(win) = web_sys::window() {
                    if self.desktop_theme {
                        if let Ok(Some(parent)) = win.parent() {
                            let data = js_sys::Object::new();
                            let _ = js_sys::Reflect::set(&data, &"type".into(), &"pssuper-theme-preference".into());
                            let _ = js_sys::Reflect::set(&data, &"theme".into(), &value.into());
                            let _ = parent.post_message(&data, &win.location().origin().unwrap_or_default());
                        }
                    } else if let Ok(Some(storage)) = win.local_storage() { let _ = storage.set_item("powerslidesuper-ui-theme", value); }
                }
            }
        }
        DESKTOP_SAVE_AS_PENDING.with(|p| {
            if std::mem::replace(&mut *p.borrow_mut(), false) {
                if let Some(d) = self.app.session.active() {
                    post_parent_cloud_v93("saveAsIntent", &d.title(), "deckcraft", d.uid, None);
                }
            }
        });
        if let Some(save_as) = self.app.web_save_request.take() {
            if self.live_mode {
                self.send_live_edit("save");
            } else if let Some(d) = self.app.session.active() {
                post_parent_cloud_v93(if save_as { "saveAsIntent" } else { "saveIntent" },
                    &d.title(), "deckcraft", d.uid, None);
            }
        }
        if let Some(d) = self.app.session.active() {
            if self.cloud_seen_docs.insert(d.uid) && d.path.is_none()
                && d.title.starts_with("Presentation")
                && d.title["Presentation".len()..].chars().all(|c| c.is_ascii_digit())
            {
                post_parent_cloud_v93("nameRequest", &d.title(), "", d.uid, None);
            }
        }
        if ui.ctx().data_mut(|d| d.remove_temp::<bool>(egui::Id::new("tahoe-deckcraft-cloud-library"))).unwrap_or(false) {
            post_parent_cloud_v93("library", "", "", 0, None);
        }
        if ui.ctx().data_mut(|d| d.remove_temp::<bool>(egui::Id::new("tahoe-deckcraft-cloud-refresh"))).unwrap_or(false) {
            post_parent_cloud_v93("list", "", "", 0, None);
        }
        if let Some(action) = ui.ctx().data_mut(|d| d.remove_temp::<String>(egui::Id::new("tahoe-deckcraft-cloud-file-action"))) {
            if let Some((kind, file_id)) = action.split_once(':') {
                post_parent_cloud_v93(kind, file_id, "", 0, None);
            }
        }
        // Only the original editor owns the document. The detached Presenter and
        // audience receive copies, never write their copy over an editing session.
        if let Some(uid) = self.detached_uid {
            if self.app.show.is_some() { self.app.show = None; post_parent_presentation("focus", "", 0, ""); }
            let revision = self.app.session.active().filter(|d| d.uid == uid).map(|d| d.revision);
            let now = js_sys::Date::now();
            if revision != self.detached_revision {
                self.detached_revision = revision;
                self.detached_send_due = now + 450.0;
            }
            if self.detached_send_due > 0.0 && now >= self.detached_send_due {
                self.detached_send_due = 0.0;
                if let Some(d) = self.app.session.active().filter(|d| d.uid == uid) {
                    let name = format!("{}.deckcraft", d.title());
                    let index = d.selection.slide;
                    match self.app.run("file.saveBytes", json!({"format":"deckcraft"})) {
                        Ok(v) => if let Some(data) = v.get("data").and_then(serde_json::Value::as_str) { post_parent_presentation("data", data, index, &name); },
                        Err(e) => post_parent_presentation("error", &e.to_string(), index, ""),
                    }
                }
            }
        }
        self.sync_present_mode();
        if self.detached_uid.is_none() { self.sync_present_state(); }
        if let Some((phase, x, y)) = ui.ctx().data_mut(|d|
            d.remove_temp::<(String, f32, f32)>(egui::Id::new("tahoe-title-drag-message"))) {
            post_parent_title_drag(&phase, x, y);
        }
        if ui.ctx().data_mut(|d| d.remove_temp::<bool>(
            egui::Id::new("tahoe-deckcraft-live-edit"))).unwrap_or(false) {
            if !self.live_mode && !self.audience_mode && self.app.show.is_some() {
                if self.presenter_popup { post_parent_presentation("focus-editor", "", 0, ""); } else { post_parent_window("live-edit"); }
            }
        }
        if self.live_mode && self.live_loaded {
            // Throttle file serialization until 450ms after the last editor
            // revision, even when rapidly typing Khmer or moving objects.
            let revision = self.app.session.active().map(|d| d.revision).unwrap_or(0);
            let now = js_sys::Date::now();
            if revision != self.live_revision {
                self.live_revision = revision;
                self.live_send_due = now + 450.0;
            }
            if self.live_send_due > 0.0 && now >= self.live_send_due {
                self.live_send_due = 0.0;
                self.send_live_edit("change");
            }
        }
        self.smart.live_guard = self.app.show.is_some() || self.detached_uid.is_some();
        if !self.live_mode && !self.audience_mode && self.app.show.is_some() {
            if ui.ctx().data_mut(|d| d.remove_temp::<bool>(egui::Id::new("tahoe-present-smart"))).unwrap_or(false) {
                if !self.smart.running {
                    self.smart.input.clear();
                    set_native_smart_input("");
                    self.smart.status.clear();
                }
                self.smart.open = true;
                ui.ctx().request_repaint();
            }
            self.smart.ui(ui.ctx(), &mut self.app);
            ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("tahoe-present-smart-open"), self.smart.open));
        }
        if self.app.show.is_none() {
            let take = |key: egui::Id| ui.ctx().data_mut(|d| {
                let clicked = d.get_temp::<bool>(key).unwrap_or(false);
                if clicked { d.insert_temp(key, false); }
                clicked
            });
            for (action, command) in [("close", "close"), ("minimize", "minimize"), ("zoom", "zoom")] {
                if take(egui::Id::new(("tahoe-deckcraft-window", action))) {
                    post_parent_window(command);
                }
            }
            if take(egui::Id::new("tahoe-smart-quick")) {
                // Source is always slide zero; no source slides are added in front of it.
                if self.app.session.active().is_some_and(|d| d.doc.slides.first().is_some_and(|s| s.name == "✦ Smart Generate Input")) {
                    let _ = self.app.run("slide.go", json!({"index": 0}));
                }
                self.smart.open = true;
            }
            if take(egui::Id::new("tahoe-bible-quick")) {
                self.bible.open = true;
            }
            if take(egui::Id::new("powerslidesuper-scripture-quick")) && self.scripture_enabled {
                post_parent_window("search-scripture");
            }
            if take(egui::Id::new("tahoe84-bible-app")) && web_super {
                post_parent_window("open-bible-app");
            }
            if take(egui::Id::new("tahoe-song-quick")) {
                self.song.open = true;
            }
            self.smart.ui(ui.ctx(), &mut self.app);
            self.bible.ui(ui.ctx(), &mut self.app);
            self.song_tools.poll_menu(ui.ctx(), &mut self.app);
            self.song.ui(ui.ctx(), &mut self.app);
            self.typography.ui(ui.ctx(), &mut self.app);
            if super_editor { quick_format::poll(ui.ctx(), &mut self.app); }
        }
        // Synchronize AFTER every editor and generator window has been drawn.
        // The HTML search is outside the canvas, so egui's z-order alone
        // cannot prevent it from covering a dialog or swallowing its clicks.
        let blocked = rect.is_some() && (
            self.app.dialog.is_some()
            || self.app.palette.is_some()
            || self.app.opening.is_some()
            || self.app.doc_window.is_some()
            || self.app.show.is_some()
            || self.typography.open
            || quick_format::background_open()
            || quick_format::color_open()
            || self.smart.open
            || self.bible.open
            || self.song.open
            || ui.ctx().any_popup_open()
            || ui.ctx().memory(|m| m.top_modal_layer().is_some())
            || rect.is_some_and(|r| inline_foreground_overlaps(ui.ctx(), ui.layer_id(), r))
        );
        if blocked {
            // Areas can remain visible for one extra pass after they close.
            // Ensure the overlay is restored without requiring mouse motion.
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));
        }
        sync_inline_scripture(ui.ctx(), rect, dark, self.app.session.active().map(|d| d.uid).unwrap_or(0), blocked);
    }
}

impl WebShell {
    fn send_live_edit(&mut self, action: &str) {
        if let Some(st) = self.app.session.active() {
            let name = format!("{}.deckcraft", st.title());
            let index = st.selection.slide;
            match self.app.run("file.saveBytes", json!({"format":"deckcraft"})) {
                Ok(v) => if let Some(data) = v.get("data").and_then(serde_json::Value::as_str) {
                    post_parent_live(action, data, &name, index);
                },
                Err(e) => post_parent_live("error", &e.to_string(), "", index),
            }
        }
    }

    fn sync_present_state(&mut self) {
        let state = self.app.show.as_ref().map(|show| {
            (show.state.slide, show.state.step, show.blank_name().unwrap_or(""), show.ended)
        });
        let serialized = if let Some((index, step, blank, ended)) = state {
            format!("{index}:{step}:{blank}:{ended}")
        } else {
            "off".to_string()
        };
        if serialized == self.last_show_state { return; }
        // Never report "End Show" from a newly opened audience window that
        // has not loaded its first slide. Doing so instantly closes the real
        // presenter session before the viewer has finished connecting.
        let was_presenting = !self.last_show_state.is_empty() && self.last_show_state != "off";
        self.last_show_state = serialized;
        if let Some((index, _, blank, ended)) = state {
            post_parent_presentation("state", "", index, if ended {"end"} else {blank});
        } else if was_presenting {
            post_parent_presentation("end", "", 0, "");
        }
    }

    fn sync_present_mode(&mut self) {
        let active = self.app.show.is_some() || self.detached_uid.is_some();
        if active == self.presenting {
            return;
        }
        self.presenting = active;
        post_parent_present(active);
    }
}




#[derive(Clone, Copy, PartialEq, Eq)]
enum FormatTab { TextBible, Song }
#[derive(Clone, Copy, PartialEq, Eq)]
enum SongTarget { Title, Lyrics, Verse, Chorus, Bridge, SelectedText }
impl SongTarget {
    fn label(self) -> &'static str {
        match self {
            Self::Title => "Song title",
            Self::Lyrics => "Song lyrics",
            Self::Verse => "Verse only",
            Self::Chorus => "Chorus only",
            Self::Bridge => "Bridge only",
            Self::SelectedText => "Highlighted text only",
        }
    }
    fn section(self) -> Option<&'static str> {
        match self {
            Self::Verse => Some("Verse"),
            Self::Chorus => Some("Chorus"),
            Self::Bridge => Some("Bridge"),
            _ => None,
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum SongReach { Current, All, SelectedSlides }
impl SongReach {
    fn label(self) -> &'static str {
        match self {
            Self::Current => "Current song",
            Self::All => "All songs",
            Self::SelectedSlides => "Selected song slides",
        }
    }
}
#[derive(Clone)]
struct FormatValues {
    font: String, font_size: f32, line_spacing: f32,
    set_font: bool, set_size: bool, set_spacing: bool,
    set_bold: bool, bold: bool, set_italic: bool, italic: bool,
    set_underline: bool, underline: bool, set_color: bool, color: String,
    set_align: bool, align: String, set_anchor: bool, anchor: String,
    set_baseline: bool, baseline: VerseBaseline,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum ApplyScope {
    All, Box, Selection, Headings, Verses, Content, CurrentSlide, SelectedSlides, VerseNumbers,
}
impl ApplyScope {
    fn label(self) -> &'static str {
        match self {
            Self::All => "Everything (all slides)",
            Self::Box => "This text box",
            Self::Selection => "Highlighted words only",
            Self::Headings => "Bible headings (book / chapter)",
            Self::Verses => "Bible verses (not headings)",
            Self::Content => "Other content (not Bible)",
            Self::CurrentSlide => "Everything on this slide",
            Self::SelectedSlides => "Everything on selected slides",
            Self::VerseNumbers => "Verse numbers only",
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum VerseBaseline { Normal, Super, Sub }
impl VerseBaseline {
    fn label(self) -> &'static str {
        match self { Self::Normal => "Normal", Self::Super => "Superscript", Self::Sub => "Subscript" }
    }
}
struct TypographyPanel {
    open: bool,
    tab: FormatTab,
    saved_regular: Option<FormatValues>,
    saved_song: Option<FormatValues>,
    song_target: SongTarget,
    song_reach: SongReach,
    scope: ApplyScope,
    font: String,
    font_size: f32,
    line_spacing: f32,
    set_font: bool,
    set_size: bool,
    set_spacing: bool,
    set_bold: bool, bold: bool,
    set_italic: bool, italic: bool,
    set_underline: bool, underline: bool,
    set_color: bool, color: String,
    set_align: bool, align: String,
    set_anchor: bool, anchor: String,
    set_baseline: bool,
    convert_numbers: bool, number_style: VerseNumberStyle,
    baseline: VerseBaseline,
    status: String,
    // Custom title-bar drag state (egui Window itself has no standard title bar).
    window_pos: Option<egui::Pos2>,
    window_size: egui::Vec2,
}
impl Default for TypographyPanel {
    fn default() -> Self {
        Self {
            open: false, tab: FormatTab::TextBible,
            saved_regular: None, saved_song: None,
            song_target: SongTarget::Lyrics, song_reach: SongReach::All,
            // Start with an ordinary current-slide scope and no pre-selected
            // destructive formatting. Selecting a font auto-enables Font above.
            scope: ApplyScope::CurrentSlide,
            font: BIBLE_DEFAULT_FONT.to_owned(), font_size: 40.0, line_spacing: 1.15,
            set_font: false, set_size: false, set_spacing: false,
            set_bold: false, bold: false, set_italic: false, italic: false,
            set_underline: false, underline: false, set_color: false, color: "#614000".into(),
            set_align: false, align: "center".into(),
            set_anchor: false, anchor: "top".into(), set_baseline: false,
            convert_numbers: false, number_style: VerseNumberStyle::English,
            baseline: VerseBaseline::Normal, status: String::new(),
            window_pos: None, window_size: egui::vec2(330.0, 520.0),
        }
    }
}
// Compact PowerSlidePro controls, sized and painted to match apply-formatting-mini.html.
// These paint on egui's canvas, so the existing Rust formatting commands stay in charge.
const FORMAT_ORANGE: egui::Color32 = egui::Color32::from_rgb(232, 121, 66);
const FORMAT_BORDER: egui::Color32 = egui::Color32::from_rgb(218, 221, 226);
const FORMAT_MUTED: egui::Color32 = egui::Color32::from_rgb(122, 128, 137);
const FORMAT_INK: egui::Color32 = egui::Color32::from_rgb(38, 42, 49);

fn format_rule(ui: &mut egui::Ui, width: f32) {
    let (r, _) = ui.allocate_exact_size(egui::vec2(width, 1.0), egui::Sense::hover());
    ui.painter().rect_filled(r, 0.0, egui::Color32::from_rgb(238, 240, 242));
}
fn format_tick(ui: &mut egui::Ui, checked: &mut bool, tooltip: &str) {
    let (r, response) = ui.allocate_exact_size(egui::vec2(15.0, 15.0), egui::Sense::click());
    if response.clicked() { *checked = !*checked; }
    let fill = if *checked { FORMAT_ORANGE } else { egui::Color32::WHITE };
    ui.painter().rect_filled(r, egui::CornerRadius::same(4), fill);
    ui.painter().rect_stroke(r, egui::CornerRadius::same(4),
        egui::Stroke::new(if *checked { 1.0 } else { 1.3 },
            if *checked { FORMAT_ORANGE } else { egui::Color32::from_rgb(131, 134, 139) }),
        egui::StrokeKind::Inside);
    if *checked {
        let check = egui::Stroke::new(1.8, egui::Color32::WHITE);
        ui.painter().line_segment([r.left_top() + egui::vec2(3.5, 7.5),
            r.left_top() + egui::vec2(6.5, 10.4)], check);
        ui.painter().line_segment([r.left_top() + egui::vec2(6.5, 10.4),
            r.left_top() + egui::vec2(12.0, 4.2)], check);
    }
    response.on_hover_text(tooltip);
}
fn format_segment(ui: &mut egui::Ui, text: &str, width: f32, selected: bool, enabled: bool, bold: bool) -> bool {
    let (r, response) = ui.allocate_exact_size(egui::vec2(width, 28.0),
        if enabled { egui::Sense::click() } else { egui::Sense::hover() });
    let background = if selected { egui::Color32::from_rgb(255, 237, 227) }
        else { egui::Color32::WHITE };
    let border = if selected { egui::Color32::from_rgb(235, 153, 95) } else { FORMAT_BORDER };
    let ink = if selected { egui::Color32::from_rgb(172, 78, 32) }
        else { egui::Color32::from_rgb(69, 74, 83) };
    ui.painter().rect_filled(r, egui::CornerRadius::same(6), background);
    ui.painter().rect_stroke(r, egui::CornerRadius::same(6), egui::Stroke::new(1.0, border),
        egui::StrokeKind::Inside);
    ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, text,
        if bold { egui::FontId::proportional(13.0) } else { egui::FontId::proportional(12.0) },
        if enabled { ink } else { egui::Color32::from_gray(179) });
    enabled && response.clicked()
}
fn format_label(ui: &mut egui::Ui, label: &str, width: f32) {
    ui.add_sized([width, 28.0], egui::Label::new(
        egui::RichText::new(label).size(11.0).color(egui::Color32::from_rgb(91, 96, 105))));
}
fn format_section(ui: &mut egui::Ui, label: &str) {
    ui.label(egui::RichText::new(label).size(10.0).strong().color(FORMAT_MUTED));
}

// Keep all edges of the formatting window visible in the PowerSlidePro viewport.
fn clamp_format_window(pos: egui::Pos2, viewport: egui::Rect, size: egui::Vec2) -> egui::Pos2 {
    let max_x = (viewport.right() - size.x).max(viewport.left());
    let max_y = (viewport.bottom() - size.y).max(viewport.top());
    egui::pos2(
        pos.x.clamp(viewport.left(), max_x),
        pos.y.clamp(viewport.top(), max_y),
    )
}

impl TypographyPanel {
    fn values(&self) -> FormatValues {
        FormatValues {
            font:self.font.clone(),font_size:self.font_size,line_spacing:self.line_spacing,
            set_font:self.set_font,set_size:self.set_size,set_spacing:self.set_spacing,
            set_bold:self.set_bold,bold:self.bold,set_italic:self.set_italic,italic:self.italic,
            set_underline:self.set_underline,underline:self.underline,set_color:self.set_color,color:self.color.clone(),
            set_align:self.set_align,align:self.align.clone(),set_anchor:self.set_anchor,anchor:self.anchor.clone(),
            set_baseline:self.set_baseline,baseline:self.baseline,
        }
    }
    fn restore(&mut self,v:FormatValues) {
        self.font=v.font;self.font_size=v.font_size;self.line_spacing=v.line_spacing;
        self.set_font=v.set_font;self.set_size=v.set_size;self.set_spacing=v.set_spacing;
        self.set_bold=v.set_bold;self.bold=v.bold;self.set_italic=v.set_italic;self.italic=v.italic;
        self.set_underline=v.set_underline;self.underline=v.underline;self.set_color=v.set_color;self.color=v.color;
        self.set_align=v.set_align;self.align=v.align;self.set_anchor=v.set_anchor;self.anchor=v.anchor;
        self.set_baseline=v.set_baseline;self.baseline=v.baseline;
    }
    fn switch_tab(&mut self,to:FormatTab) {
        if self.tab==to {return;}
        let old=self.values();
        match self.tab {FormatTab::TextBible=>self.saved_regular=Some(old),FormatTab::Song=>self.saved_song=Some(old)}
        let next=match to {
            FormatTab::TextBible=>self.saved_regular.clone(),
            FormatTab::Song=>self.saved_song.clone(),
        };
        if let Some(v)=next {self.restore(v);}
        else if to==FormatTab::Song {
            self.font=BIBLE_DEFAULT_FONT.into();self.font_size=40.0;self.line_spacing=1.3;
            self.set_font=true;self.set_size=true;self.set_spacing=false;
            self.set_bold=false;self.bold=false;self.set_italic=false;self.italic=false;
            self.set_underline=false;self.underline=false;self.set_color=false;self.color="#ffffff".into();
            self.set_align=false;self.align="center".into();self.set_anchor=false;self.anchor="top".into();
            self.set_baseline=false;self.baseline=VerseBaseline::Normal;
        }
        self.tab=to;
        self.status.clear();
    }
    fn selected_count(&self) -> u8 {
        let style = self.set_bold || self.set_italic || self.set_underline;
        let mut count = self.set_font as u8 + self.set_size as u8 + style as u8
            + self.set_color as u8 + self.set_spacing as u8 + self.set_align as u8
            + self.set_anchor as u8;
        if self.tab==FormatTab::TextBible && self.scope == ApplyScope::VerseNumbers {
            count += self.set_baseline as u8 + self.convert_numbers as u8;
        } else {
            count += self.set_baseline as u8;
        }
        count
    }

    fn ui(&mut self, ctx: &egui::Context, app: &mut SlideApp) {
        let ribbon_open = ctx.data_mut(|d| {
            let key = egui::Id::new("tahoe-format-apply-open");
            let clicked = d.get_temp::<bool>(key).unwrap_or(false);
            if clicked { d.insert_temp(key, false); }
            clicked
        });
        let song_open=ctx.data_mut(|d|{
            let id=egui::Id::new("tahoe-format-song-open");
            let value=d.get_temp::<bool>(id).unwrap_or(false);
            if value {d.insert_temp(id,false);}
            value
        });
        if ribbon_open {
            self.switch_tab(FormatTab::TextBible);
            // Apply to the selected text box by default; when no text box is
            // selected, operate on the current slide, never silently restrict
            // the user to a Bible verse number.
            if let Some(doc)=app.session.active() {
                let has_shape=!doc.selection.shapes.is_empty() || doc.selection.text.is_some();
                self.scope=if has_shape {ApplyScope::Box}else{ApplyScope::CurrentSlide};
            }
            self.open=true;
        }
        if song_open { self.switch_tab(FormatTab::Song);self.open=true; }
        if !self.open { return; }
        let mut apply_now = false;
        let mut close_now = false;
        let mut header_drag = egui::Vec2::ZERO;
        let viewport = ctx.content_rect();
        let initial = self.window_pos.unwrap_or_else(|| viewport.center() - self.window_size * 0.5);
        let position = clamp_format_window(initial, viewport, self.window_size);
        self.window_pos = Some(position);
        // 330 CSS-pixel panel, 37px header, 10px body padding, and 45px footer.
        let shown = egui::Window::new("Apply Formatting")
            .id(egui::Id::new("tahoe-typography-apply"))
            .title_bar(false)
            .fixed_pos(position)
            .default_width(330.0)
            .min_width(330.0)
            .resizable(false)
            .collapsible(false)
            .frame(egui::Frame::NONE
                .fill(egui::Color32::WHITE)
                .corner_radius(egui::CornerRadius::same(11))
                .stroke(egui::Stroke::new(1.0, FORMAT_BORDER))
                .shadow(egui::Shadow {
                    offset: [0, 12], blur: 36, spread: 0,
                    color: egui::Color32::from_black_alpha(32),
                }))
            .show(ctx, |ui| {
                ui.set_width(330.0);
                ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
                ui.visuals_mut().override_text_color = Some(FORMAT_INK);
                // Header is independent of the padded form, with a full-width rule.
                let title = ui.allocate_ui_with_layout(egui::vec2(330.0, 36.0),
                    egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        ui.add_space(11.0);
                        ui.label(egui::RichText::new("Apply Formatting").size(13.0).strong());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.add_space(7.0);
                            if ui.add(egui::Button::new(
                                egui::RichText::new("×").size(22.0).color(egui::Color32::from_rgb(133,137,145)))
                                .frame(false).min_size(egui::vec2(24.0, 26.0))).clicked() {
                                close_now = true;
                            }
                        });
                    });
                // Capture drags from the title area, never the close button.
                let drag_zone = egui::Rect::from_min_max(
                    title.response.rect.min,
                    egui::pos2(title.response.rect.right() - 38.0, title.response.rect.bottom()),
                );
                let drag = ui.interact(drag_zone, ui.id().with("format-title-drag"), egui::Sense::drag())
                    .on_hover_cursor(egui::CursorIcon::Grab);
                if drag.dragged() { header_drag += drag.drag_delta(); }
                format_rule(ui, 330.0);
                egui::Frame::NONE.inner_margin(egui::Margin::symmetric(10, 10)).show(ui, |ui| {
                    ui.set_width(310.0);
                    ui.spacing_mut().item_spacing = egui::vec2(6.0, 5.0);
                    ui.spacing_mut().interact_size.y = 29.0;
                    ui.visuals_mut().widgets.inactive.bg_fill = egui::Color32::from_rgb(248, 249, 250);
                    ui.visuals_mut().widgets.inactive.bg_stroke = egui::Stroke::new(1.0, FORMAT_BORDER);
                    ui.visuals_mut().widgets.hovered.bg_stroke = egui::Stroke::new(1.0, FORMAT_ORANGE);
                    ui.visuals_mut().widgets.active.bg_stroke = egui::Stroke::new(1.0, FORMAT_ORANGE);

                    // Additional tab uses the exact same compact formatting controls.
                    ui.horizontal(|ui|{
                        ui.spacing_mut().item_spacing.x=4.0;
                        if format_segment(ui,"Apply Formatting",150.0,self.tab==FormatTab::TextBible,true,false) {
                            self.switch_tab(FormatTab::TextBible);
                        }
                        if format_segment(ui,"Song Formatting",150.0,self.tab==FormatTab::Song,true,false) {
                            self.switch_tab(FormatTab::Song);
                        }
                    });
                    ui.add_space(9.0);
                    format_section(ui, "APPLY TO");
                    ui.add_space(5.0);
                    if self.tab==FormatTab::Song {
                        egui::ComboBox::from_id_salt("tahoe-song-apply-target")
                            .selected_text(self.song_target.label()).width(310.0)
                            .show_ui(ui,|ui|{
                                for t in [SongTarget::Title,SongTarget::Lyrics,SongTarget::Verse,
                                    SongTarget::Chorus,SongTarget::Bridge,SongTarget::SelectedText] {
                                    ui.selectable_value(&mut self.song_target,t,t.label());
                                }
                            });
                        ui.add_space(5.0);
                        egui::ComboBox::from_id_salt("tahoe-song-apply-reach")
                            .selected_text(self.song_reach.label()).width(310.0)
                            .show_ui(ui,|ui|{
                                for reach in [SongReach::Current,SongReach::All,SongReach::SelectedSlides]{
                                    ui.selectable_value(&mut self.song_reach,reach,reach.label());
                                }
                            });
                    } else {
                    egui::ComboBox::from_id_salt("tahoe-format-scope")
                        .selected_text(self.scope.label())
                        .width(310.0)
                        .show_ui(ui, |ui| {
                            for scope in [ApplyScope::Box, ApplyScope::Selection, ApplyScope::Headings,
                                ApplyScope::Verses, ApplyScope::VerseNumbers, ApplyScope::Content,
                                ApplyScope::CurrentSlide, ApplyScope::SelectedSlides, ApplyScope::All] {
                                ui.selectable_value(&mut self.scope, scope, scope.label());
                            }
                        });
                    }
                    ui.add_space(11.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        format_section(ui, "FORMATTING");
                        ui.label(egui::RichText::new("· check to change").size(10.0).color(FORMAT_MUTED));
                    });
                    ui.add_space(7.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        format_tick(ui, &mut self.set_font, "Change font");
                        format_label(ui, "Font", 42.0);
                        // The font picker must remain usable even when Font is unchecked:
                        // picking a family is itself an explicit request to change the font.
                        ui.add_enabled_ui(true, |ui| {
                            egui::ComboBox::from_id_salt("tahoe-apply-font")
                                .selected_text(&self.font).width(156.0).show_ui(ui, |ui| {
                                    for family in deckcraft_fonts::FontDb::global().families() {
                                        if ui.selectable_value(&mut self.font, family.clone(), &family).clicked() {
                                            self.set_font = true;
                                            request_selected_desktop_font(&family);
                                        }
                                    }
                                });
                        });
                        ui.add_enabled(self.set_size, egui::DragValue::new(&mut self.font_size)
                            .range(1.0..=200.0).speed(0.5).min_decimals(0).max_decimals(1)
                            .suffix(""));
                        format_tick(ui, &mut self.set_size, "Apply font size");
                    });
                    ui.add_space(7.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 5.0;
                        let mut style_enabled = self.set_bold || self.set_italic || self.set_underline;
                        format_tick(ui, &mut style_enabled, "Change text style");
                        if style_enabled != (self.set_bold || self.set_italic || self.set_underline) {
                            self.set_bold = style_enabled;
                            self.set_italic = style_enabled;
                            self.set_underline = style_enabled;
                        }
                        format_label(ui, "Style", 42.0);
                        for (label, on, set, bold) in [
                            ("B", &mut self.bold, &mut self.set_bold, true),
                            ("I", &mut self.italic, &mut self.set_italic, false),
                            ("U", &mut self.underline, &mut self.set_underline, false),
                        ] {
                            if format_segment(ui, label, 58.0, *on, style_enabled, bold) {
                                *on = !*on;
                                *set = true;
                            }
                        }
                        format_tick(ui, &mut self.set_color, "Apply text color");
                        let mut color = egui::Color32::from_rgb(
                            u8::from_str_radix(self.color.get(1..3).unwrap_or("61"), 16).unwrap_or(97),
                            u8::from_str_radix(self.color.get(3..5).unwrap_or("40"), 16).unwrap_or(64),
                            u8::from_str_radix(self.color.get(5..7).unwrap_or("00"), 16).unwrap_or(0));
                        ui.add_enabled_ui(self.set_color, |ui| {
                            ui.color_edit_button_srgba(&mut color);
                        });
                        self.color = format!("#{:02x}{:02x}{:02x}", color.r(), color.g(), color.b());
                    });
                    if self.tab==FormatTab::TextBible && self.scope == ApplyScope::VerseNumbers {
                        ui.add_space(10.0);
                        format_rule(ui, 310.0);
                        ui.add_space(9.0);
                        format_section(ui, "VERSE NUMBERS");
                        ui.add_space(7.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            format_tick(ui, &mut self.set_baseline, "Change verse number position");
                            format_label(ui, "Position", 42.0);
                            for (mode, label) in [
                                (VerseBaseline::Normal, "Normal"),
                                (VerseBaseline::Super, "X²"),
                                (VerseBaseline::Sub, "X₂"),
                            ] {
                                if format_segment(ui, label, 76.0, self.baseline == mode, true, false) {
                                    self.baseline = mode;
                                    self.set_baseline = true;
                                }
                            }
                        });
                        ui.add_space(7.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            format_tick(ui, &mut self.convert_numbers, "Convert verse number digits");
                            format_label(ui, "Digits", 42.0);
                            for (mode, label) in [
                                (VerseNumberStyle::English, "123"),
                                (VerseNumberStyle::Khmer, "១២៣"),
                            ] {
                                if format_segment(ui, label, 115.0, self.number_style == mode, true, false) {
                                    self.number_style = mode;
                                    self.convert_numbers = true;
                                }
                            }
                        });
                    }
                    ui.add_space(10.0);
                    format_rule(ui, 310.0);
                    ui.add_space(7.0);
                    egui::CollapsingHeader::new(
                        egui::RichText::new("More options").size(11.0)
                            .color(egui::Color32::from_rgb(102, 108, 116)))
                        .id_salt("tahoe-apply-more")
                        .default_open(true).show(ui, |ui| {
                            ui.spacing_mut().item_spacing = egui::vec2(6.0, 7.0);
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                format_tick(ui, &mut self.set_spacing, "Change line spacing");
                                format_label(ui, "Spacing", 57.0);
                                ui.add_enabled(self.set_spacing, egui::DragValue::new(&mut self.line_spacing)
                                    .range(0.5..=4.0).speed(0.05).min_decimals(1).max_decimals(2));
                            });
                            ui.horizontal(|ui| {
                                format_tick(ui, &mut self.set_align, "Change text alignment");
                                format_label(ui, "Align", 57.0);
                                ui.add_enabled_ui(self.set_align, |ui| {
                                    egui::ComboBox::from_id_salt("tahoe-apply-align")
                                        .selected_text(&self.align).width(218.0).show_ui(ui, |ui| {
                                            for v in ["left", "center", "right", "justify"] {
                                                ui.selectable_value(&mut self.align, v.to_owned(), v);
                                            }
                                        });
                                });
                            });
                            ui.horizontal(|ui| {
                                format_tick(ui, &mut self.set_anchor, "Change vertical alignment");
                                format_label(ui, "Vertical", 57.0);
                                ui.add_enabled_ui(self.set_anchor, |ui| {
                                    egui::ComboBox::from_id_salt("tahoe-apply-anchor")
                                        .selected_text(&self.anchor).width(218.0).show_ui(ui, |ui| {
                                            for v in ["top", "middle", "bottom"] {
                                                ui.selectable_value(&mut self.anchor, v.to_owned(), v);
                                            }
                                        });
                                });
                            });
                            if self.tab==FormatTab::Song || self.scope != ApplyScope::VerseNumbers {
                                ui.horizontal(|ui| {
                                    format_tick(ui, &mut self.set_baseline, "Change text baseline");
                                    format_label(ui, "Position", 57.0);
                                    ui.add_enabled_ui(self.set_baseline, |ui| {
                                        egui::ComboBox::from_id_salt("tahoe-apply-baseline")
                                            .selected_text(self.baseline.label()).width(218.0).show_ui(ui, |ui| {
                                                for v in [VerseBaseline::Normal, VerseBaseline::Super, VerseBaseline::Sub] {
                                                    ui.selectable_value(&mut self.baseline, v, v.label());
                                                }
                                            });
                                    });
                                });
                            }
                        });
                });
                format_rule(ui, 330.0);
                ui.allocate_ui_with_layout(egui::vec2(330.0, 44.0),
                    egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        ui.add_space(10.0);
                        ui.label(egui::RichText::new(format!("{} selected", self.selected_count()))
                            .size(10.0).color(egui::Color32::from_rgb(139, 144, 152)));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.add_space(10.0);
                            let button = egui::Button::new(
                                egui::RichText::new("Apply").strong().color(egui::Color32::WHITE))
                                .fill(FORMAT_ORANGE).stroke(egui::Stroke::new(1.0, FORMAT_ORANGE))
                                .corner_radius(6);
                            if ui.add_sized([61.0, 29.0], button).clicked() { apply_now = true; }
                            ui.add_space(7.0);
                            if ui.add_sized([65.0, 29.0],
                                egui::Button::new("Cancel").fill(egui::Color32::WHITE)
                                    .stroke(egui::Stroke::new(1.0, FORMAT_BORDER)).corner_radius(6))
                                .clicked() { close_now = true; }
                        });
                    });
                if !self.status.is_empty() {
                    ui.add_sized([330.0, 18.0],
                        egui::Label::new(egui::RichText::new(&self.status).size(10.0).color(FORMAT_MUTED)));
                }
            });
        if let Some(window) = shown {
            self.window_size = window.response.rect.size();
        }
        if header_drag != egui::Vec2::ZERO {
            self.window_pos = Some(clamp_format_window(position + header_drag, viewport, self.window_size));
            ctx.request_repaint();
        }
        if close_now { self.open = false; }
        if apply_now {
            self.status = match if self.tab==FormatTab::Song {
                app.grouped_undo("Song Formatting", |app| self.apply(app))
            } else { self.apply(app) } {
                Ok(n) => format!("Applied formatting to {n} text item(s)."),
                Err(e) => e,
            };
        }
    }
    fn apply_to_selected(&self, app: &mut SlideApp) -> Result<(), String> {
        if self.set_font && !self.font.trim().is_empty() {
            // Explicitly activate bundled/installed families for previously saved
            // format settings too, not only when a dropdown item was clicked.
            // The font receiver repaints once asynchronous bytes arrive.
            request_selected_desktop_font(self.font.trim());
            app.run("format.font", json!({"family":self.font.trim()}))?;
        }
        if self.set_size {
            app.run("format.size", json!({"size":self.font_size.clamp(1.0,200.0)}))?;
        }
        if self.set_spacing {
            app.run("format.lineSpacing", json!({"lines":self.line_spacing.clamp(0.5,4.0)}))?;
        }
        if self.set_bold { app.run("format.bold",json!({"on":self.bold}))?; }
        if self.set_italic { app.run("format.italic",json!({"on":self.italic}))?; }
        if self.set_underline { app.run("format.underline",json!({"on":self.underline}))?; }
        if self.set_color { app.run("format.color",json!({"color":self.color.trim()}))?; }
        if self.set_align { app.run("format.align",json!({"align":self.align}))?; }
        if self.set_anchor { app.run("format.anchor",json!({"anchor":self.anchor}))?; }
        if self.set_baseline && (self.tab==FormatTab::Song || self.scope != ApplyScope::VerseNumbers) {
            match self.baseline {
                VerseBaseline::Normal => {
                    app.run("format.superscript",json!({"on":false}))?;
                    app.run("format.subscript",json!({"on":false}))?;
                }
                VerseBaseline::Super => { app.run("format.superscript",json!({"on":true}))?; }
                VerseBaseline::Sub => { app.run("format.subscript",json!({"on":true}))?; }
            }
        }
        Ok(())
    }
    // Song tab reuses precisely the same checked formatting commands as the
    // regular Apply Formatting panel, but limits targets to PowerSlidePro songs.
    fn apply_song(&self,app:&mut SlideApp)->Result<usize,String> {
        let state=app.session.active().ok_or_else(||"No active presentation.".to_string())?;
        let current=state.selection.slide;
        let selected_slide_ids=state.selection.slides.clone();
        let selected_text=state.selection.text.clone();
        if self.set_color &&
            (self.color.len()!=7 || !self.color.starts_with('#') || !self.color[1..].chars().all(|c|c.is_ascii_hexdigit())) {
            return Err("Color must be hexadecimal, for example #112233.".into());
        }
        if self.song_target==SongTarget::SelectedText {
            if !state.doc.slides.get(current).is_some_and(|s|s.name.starts_with("Song · ")||
                s.name.starts_with("Song Part · ")) {
                return Err("Select lyrics or title on a Song slide first.".into());
            }
            if !selected_text.as_ref().is_some_and(|t|t.is_range()&&!t.notes) {
                return Err("Highlight text inside a Song slide first.".into());
            }
            self.apply_to_selected(app)?;
            return Ok(1);
        }
        // A range holds original Unicode *character* offsets in the stored
        // lyric body. Convert to (paragraph, character) immediately before
        // calling text.select so Khmer combining marks stay intact.
        let mut targets:Vec<(usize,deckcraft_engine::model::ShapeId,Option<(usize,usize)>,usize)> = Vec::new();
        for (index,slide) in state.doc.slides.iter().enumerate() {
            let source=slide.name.starts_with("Song · ");
            let part=slide.name.starts_with("Song Part · ");
            if !source&&!part {continue;}
            if self.song_reach==SongReach::Current&&index!=current {continue;}
            if self.song_reach==SongReach::SelectedSlides&&!selected_slide_ids.contains(&slide.id) {continue;}
            if self.song_target==SongTarget::Title {
                if let Some(shape)=slide.shapes.first().filter(|s|s.text.is_some()) {
                    targets.push((index,shape.id,None,0));
                }
            } else if self.song_target==SongTarget::Lyrics {
                if let Some(shape)=slide.shapes.get(1).filter(|s|s.text.is_some()) {
                    targets.push((index,shape.id,None,1));
                }
            } else if let Some(section)=self.song_target.section() {
                if source {
                    if let (Some(shape),Some(meta))=(slide.shapes.get(1),
                        song_v2::read_song_note(app,index,song_v2::SOURCE_TAG)) {
                        if meta["lyrics"].as_str()==shape.text.as_ref().map(text_body_plain).as_deref() {
                            for mark in meta["sections"].as_array().into_iter().flatten() {
                                if mark["type"].as_str()!=Some(section) {continue;}
                                if let (Some(start),Some(end))=(mark["start"].as_u64(),mark["end"].as_u64()) {
                                    if end>start {targets.push((index,shape.id,Some((start as usize,end as usize)),1));}
                                }
                            }
                        }
                    }
                } else if song_v2::read_song_note(app,index,song_v2::PART_TAG)
                    .and_then(|meta|meta["section"].as_str().map(str::to_owned))
                    .as_deref()==Some(section) {
                    if let Some(shape)=slide.shapes.get(1).filter(|s|s.text.is_some()){
                        targets.push((index,shape.id,None,1));
                    }
                }
            }
        }
        if targets.is_empty() {
            return Err("No matching Song text. Choose a Song slide or mark Verse/Chorus/Bridge first.".into());
        }
        let mut count=0;
        for (index,id,range,slot) in targets {
            app.run("slide.go",json!({"index":index}))?;
            if let Some((start,end))=range {
                let body=app.session.active()
                    .and_then(|st|st.doc.slides.get(index))
                    .and_then(|sl|sl.shape(id))
                    .and_then(|sh|sh.text.as_ref())
                    .ok_or_else(||"Song lyrics are unavailable.".to_string())?;
                let len:usize=body.paragraphs.iter().map(|p|p.text().chars().count()).sum::<usize>()
                    +body.paragraphs.len().saturating_sub(1);
                if end>len {return Err("Song section has changed. Re-mark it before formatting.".into());}
                let start_pos=song_position(body,start);
                let end_pos=song_position(body,end);
                app.run("text.edit",json!({"id":id}))?;
                app.run("text.select",json!({
                    "anchor":[start_pos.0,start_pos.1],
                    "caret":[end_pos.0,end_pos.1]
                }))?;
                self.apply_to_selected(app)?;
                app.run("text.exit",json!({}))?;
            }else {
                app.run("selection.select",json!({"ids":[id]}))?;
                self.apply_to_selected(app)?;
            }
            // Keep the source's saved style metadata updated for future splits.
            let key=if let Some(section)=self.song_target.section() {
                format!("section_formats.{section}")
            }else if slot==0 {"title_format".into()}else{"lyrics_format".into()};
            song_v2::merge_song_format(app,index,&key,&self.format_patch())?;
            count+=1;
        }
        app.run("slide.go",json!({"index":current}))?;
        // Restore object selection only; do not create a bogus text selection.
        if let Some(state)=app.session.active(){
            let ids=state.doc.slides.get(current).map(|s|s.shapes.iter().map(|x|x.id).collect::<Vec<_>>()).unwrap_or_default();
            let prior_shapes:Vec<_>=state.selection.shapes.iter().copied().filter(|id|ids.contains(id)).collect();
            if !prior_shapes.is_empty(){let _=app.run("selection.select",json!({"ids":prior_shapes}));}
        }
        Ok(count)
    }
    fn format_patch(&self)->serde_json::Value {
        let mut patch=json!({});
        if self.set_font {patch["font"]=json!(self.font.trim());}
        if self.set_size {patch["size"]=json!(self.font_size);}
        if self.set_spacing {patch["line_spacing"]=json!(self.line_spacing);}
        if self.set_bold {patch["bold"]=json!(self.bold);}
        if self.set_italic {patch["italic"]=json!(self.italic);}
        if self.set_underline {patch["underline"]=json!(self.underline);}
        if self.set_color {patch["color"]=json!(self.color.trim());}
        if self.set_align {patch["align"]=json!(self.align);}
        if self.set_anchor {patch["anchor"]=json!(self.anchor);}
        if self.set_baseline {patch["baseline"]=json!(match self.baseline {
            VerseBaseline::Normal=>"normal",VerseBaseline::Super=>"super",VerseBaseline::Sub=>"sub",
        });}
        patch
    }
    fn apply(&self, app: &mut SlideApp) -> Result<usize, String> {
        if self.tab==FormatTab::Song { return self.apply_song(app); }
        let Some(state) = app.session.active() else { return Err("No active presentation.".into()) };
        let current = state.selection.slide;
        if self.set_color && (self.color.len()!=7 || !self.color.starts_with('#') || !self.color[1..].chars().all(|c|c.is_ascii_hexdigit())) {
            return Err("Color must be a hexadecimal value like #112233.".into());
        }
        if self.scope == ApplyScope::Selection {
            if !state.selection.text.as_ref().is_some_and(|t| t.is_range()) {
                return Err("Highlight characters inside a text box first.".into());
            }
            self.apply_to_selected(app)?;
            return Ok(1);
        }
        let prior_shapes = state.selection.shapes.clone();
        let prior_text_shape = state.selection.text.as_ref().map(|t| t.shape);
        let selected_slides = state.selection.slides.clone();
        let slides = &state.doc.slides;
        let mut targets: Vec<(usize, Vec<deckcraft_engine::model::ShapeId>)> = Vec::new();
        for (index,slide) in slides.iter().enumerate() {
            if slide.name == "✦ Smart Generate Input" { continue; }
            if self.scope == ApplyScope::CurrentSlide && index != current { continue; }
            if self.scope == ApplyScope::SelectedSlides && !selected_slides.contains(&slide.id) { continue; }
            let is_bible = slide.name.starts_with("Bible · ");
            let has_heading = is_bible && slide.shapes.len() > 1;
            let ids: Vec<_> = slide.shapes.iter().enumerate().filter_map(|(n,shape)| {
                if shape.text.is_none() { return None; }
                let is_current = index == current &&
                    (prior_shapes.contains(&shape.id) || prior_text_shape == Some(shape.id));
                let is_heading = has_heading && n == 0;
                let included = match self.scope {
                    ApplyScope::All | ApplyScope::CurrentSlide | ApplyScope::SelectedSlides => true,
                    ApplyScope::Box => is_current,
                    ApplyScope::Selection => false,
                    ApplyScope::Headings => is_heading,
                    ApplyScope::Verses | ApplyScope::VerseNumbers => is_bible && !is_heading,
                    ApplyScope::Content => !is_bible,
                };
                included.then_some(shape.id)
            }).collect();
            if !ids.is_empty() { targets.push((index,ids)); }
        }
        if targets.is_empty() {
            return Err("No matching text boxes. Select a box or choose a different Apply To scope.".into());
        }
        let mut count = 0;
        for (index,ids) in targets {
            app.run("slide.go", json!({"index":index}))?;
            for id in ids {
                if self.scope == ApplyScope::VerseNumbers {
                    let paragraphs: Vec<_> = app.session.active()
                        .and_then(|st| st.doc.slides.get(index))
                        .and_then(|sl| sl.shape(id))
                        .and_then(|sh| sh.text.as_ref())
                        .map(|body| body.paragraphs.iter().enumerate().filter_map(|(i,p)| {
                            let plain = p.runs.iter().map(|r| r.text.as_str()).collect::<String>();
                            let n = plain.chars().take_while(|c| c.is_ascii_digit() || ('០'..='៩').contains(c)).count();
                            (n > 0).then_some((i,n,plain.chars().take(n).collect::<String>()))
                        }).collect()).unwrap_or_default();
                    for (para,n,prefix) in paragraphs {
                        app.run("text.edit", json!({"id":id,"at":[para,0]}))?;
                        app.run("text.select", json!({"anchor":[para,0],"caret":[para,n]}))?;
                        let mut new_len = n;
                        if self.convert_numbers && self.number_style != VerseNumberStyle::Source {
                            if let Ok(number) = normalize_digits(&prefix).parse::<usize>() {
                                let converted = format_bible_number(number,self.number_style);
                                new_len = converted.chars().count();
                                app.run("text.insert",json!({"text":converted}))?;
                                app.run("text.select",json!({"anchor":[para,0],"caret":[para,new_len]}))?;
                            }
                        }
                        self.apply_to_selected(app)?;
                        if self.set_baseline {
                            match self.baseline {
                                VerseBaseline::Normal => {
                                    app.run("format.superscript", json!({"on":false}))?;
                                    app.run("format.subscript", json!({"on":false}))?;
                                }
                                VerseBaseline::Super => { app.run("format.superscript", json!({"on":true}))?; }
                                VerseBaseline::Sub => { app.run("format.subscript", json!({"on":true}))?; }
                            }
                        }
                        count += 1;
                    }
                    app.run("text.exit", json!({}))?;
                } else {
                    app.run("selection.select", json!({"ids":[id]}))?;
                    self.apply_to_selected(app)?;
                    count += 1;
                }
            }
        }
        app.run("slide.go", json!({"index":current}))?;
        if !prior_shapes.is_empty() {
            let _ = app.run("selection.select", json!({"ids":prior_shapes}));
        } else if let Some(id) = prior_text_shape {
            let _ = app.run("selection.select", json!({"ids":[id]}));
        }
        Ok(count)
    }
}

// Absolute Unicode-character offset (line separators count as one character)
// to a PowerSlidePro text selection position.
fn song_position(body:&deckcraft_engine::model::text::TextBody, mut index:usize)->(usize,usize) {
    for (para,p) in body.paragraphs.iter().enumerate() {
        let length=p.text().chars().count();
        if index<=length {return (para,index);}
        index=index.saturating_sub(length+1);
    }
    let last=body.paragraphs.len().saturating_sub(1);
    (last,body.paragraphs.last().map_or(0,|p|p.text().chars().count()))
}


#[derive(Clone)]
struct BibleVerse {
    number: usize,
    text: String,
}

struct BibleBook {
    id: String,
    name: String,
    chapters: Vec<Vec<BibleVerse>>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum VerseNumberStyle { Khmer, English, Source }
impl VerseNumberStyle {
    fn label(self) -> &'static str { match self { Self::Khmer => "Khmer (១២៣)", Self::English => "English (123)", Self::Source => "Bible source" } }
}
fn format_bible_number(n: usize, style: VerseNumberStyle) -> String {
    let digits = n.to_string();
    if style == VerseNumberStyle::Khmer { digits.chars().map(|c| char::from_u32(c as u32 - '0' as u32 + '០' as u32).unwrap_or(c)).collect() } else { digits }
}
fn bible_reference(name: &str, chapter: usize, first: usize, last: usize, style: VerseNumberStyle) -> String {
    let c = format_bible_number(chapter, style);
    let a = format_bible_number(first, style);
    if first == last { format!("{name} {c}:{a}") } else { format!("{name} {c}:{a}–{}",format_bible_number(last,style)) }
}
const BIBLE_DEFAULT_FONT: &str = "Khmer OS battambang";
const BIBLE_BOLD_FONT: &str = "Khmer OS Battambang";

#[derive(Clone, Copy, PartialEq, Eq)]
enum BibleGroupMode {
    One,
    Two,
    Three,
    BestFit,
}

impl BibleGroupMode {
    fn label(self) -> &'static str {
        match self {
            Self::One => "1 verse / slide",
            Self::Two => "2 verses / slide",
            Self::Three => "3 verses / slide",
            Self::BestFit => "Smart Best Fit",
        }
    }
}

struct BibleGenerator {
    open: bool,
    book_index: usize,
    chapter: usize,
    verse_start: usize,
    verse_end: usize,
    loaded_book: Option<BibleBook>,
    loaded_id: String,
    loading_id: String,
    pending_book: Rc<RefCell<Option<(String, Result<String, String>)>>>,
    group_mode: BibleGroupMode,
    max_font_size: f32,
    min_font_size: f32,
    include_reference: bool,
    include_verse_numbers: bool,
    title_slide: bool,
    font_family: String,
    number_style: VerseNumberStyle,
    status: String,
}

impl Default for BibleGenerator {
    fn default() -> Self {
        Self {
            open: false,
            book_index: 0,
            chapter: 1,
            verse_start: 1,
            verse_end: 1,
            loaded_book: None,
            loaded_id: String::new(),
            loading_id: String::new(),
            pending_book: Rc::new(RefCell::new(None)),
            group_mode: BibleGroupMode::BestFit,
            max_font_size: 40.0,
            min_font_size: 20.0,
            include_reference: true,
            include_verse_numbers: true,
            title_slide: false,
            font_family: BIBLE_DEFAULT_FONT.into(),
            number_style: VerseNumberStyle::Khmer,
            status: String::new(),
        }
    }
}

impl BibleGenerator {
    fn ui(&mut self, ctx: &egui::Context, app: &mut SlideApp) {
        if !self.open {
            return;
        }

        self.poll_book_load();
        self.ensure_book_loaded(ctx);
        let mut open = self.open;
        egui::Window::new("Bible Generate · Khmer 1954")
            .id(egui::Id::new("deckcraft_bible_generator"))
            .open(&mut open)
            .default_width(470.0)
            .min_width(400.0)
            .movable(true)
            .resizable(true)
            .collapsible(false)
            .frame(egui::Frame::NONE
                .fill(egui::Color32::WHITE)
                .corner_radius(egui::CornerRadius::same(11))
                .inner_margin(egui::Margin::symmetric(12, 10))
                .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(221, 225, 230)))
                .shadow(egui::Shadow {
                    offset: [0, 12], blur: 32, spread: 0,
                    color: egui::Color32::from_black_alpha(35),
                }))
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing = egui::vec2(6.0, 5.0);
                ui.spacing_mut().interact_size.y = 27.0;
                ui.visuals_mut().override_text_color = Some(egui::Color32::from_rgb(44, 48, 55));
                ui.label("Generate Bible slides directly into the current DeckCraft presentation.");
                ui.add_space(6.0);

                let old_book = self.book_index;
                egui::ComboBox::from_id_salt("bible_book")
                    .selected_text(bible_data::BOOKS.get(self.book_index).map(|b| b.1).unwrap_or("Bible"))
                    .width(ui.available_width())
                    .show_ui(ui, |ui| {
                        for (i, (_, name, _)) in bible_data::BOOKS.iter().enumerate() {
                            ui.selectable_value(&mut self.book_index, i, *name);
                        }
                    });
                if old_book != self.book_index {
                    self.loaded_id.clear();
                    self.loading_id.clear();
                    self.loaded_book = None;
                    self.chapter = 1;
                    self.verse_start = 1;
                    self.verse_end = 1;
                    self.ensure_book_loaded(ctx);
                }

                let chapter_count = self.loaded_book.as_ref().map_or(1, |b| b.chapters.len().max(1));
                ui.horizontal(|ui| {
                    ui.label("Chapter");
                    ui.add(egui::DragValue::new(&mut self.chapter).range(1..=chapter_count).speed(0.15));
                    let verse_count = self.current_verses().len().max(1);
                    if self.verse_start > verse_count { self.verse_start = verse_count; }
                    if self.verse_end > verse_count { self.verse_end = verse_count; }
                    ui.separator();
                    ui.label("Verses");
                    ui.add(egui::DragValue::new(&mut self.verse_start).range(1..=verse_count).speed(0.15));
                    ui.label("to");
                    ui.add(egui::DragValue::new(&mut self.verse_end).range(1..=verse_count).speed(0.15));
                    if self.verse_end < self.verse_start { self.verse_end = self.verse_start; }
                });

                ui.add_space(5.0);
                egui::ComboBox::from_id_salt("bible_group_mode")
                    .selected_text(self.group_mode.label())
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.group_mode, BibleGroupMode::BestFit, BibleGroupMode::BestFit.label());
                        ui.selectable_value(&mut self.group_mode, BibleGroupMode::One, BibleGroupMode::One.label());
                        ui.selectable_value(&mut self.group_mode, BibleGroupMode::Two, BibleGroupMode::Two.label());
                        ui.selectable_value(&mut self.group_mode, BibleGroupMode::Three, BibleGroupMode::Three.label());
                    });

                ui.horizontal(|ui| {
                    ui.checkbox(&mut self.include_verse_numbers, "Verse numbers");
                    egui::ComboBox::from_id_salt("bible_number_style").selected_text(self.number_style.label()).show_ui(ui,|ui| {for mode in [VerseNumberStyle::Khmer, VerseNumberStyle::English, VerseNumberStyle::Source] {ui.selectable_value(&mut self.number_style,mode,mode.label());}});
                    ui.checkbox(&mut self.include_reference, "Reference");
                    ui.checkbox(&mut self.title_slide, "Title slide");
                });

                ui.horizontal(|ui| {
                    ui.label("Max font");
                    ui.add(egui::Slider::new(&mut self.max_font_size, 20.0..=54.0).suffix(" pt"));
                    ui.label("Min");
                    ui.add(egui::Slider::new(&mut self.min_font_size, 12.0..=32.0).suffix(" pt"));
                });
                if self.min_font_size > self.max_font_size {
                    self.min_font_size = self.max_font_size;
                }

                ui.horizontal(|ui| {
                    ui.label("Font");
                    let families = deckcraft_fonts::FontDb::global().families();
                    egui::ComboBox::from_id_salt("bible_font_family")
                        .selected_text(if self.font_family.trim().is_empty() { "Theme font" } else { self.font_family.as_str() })
                        .width(220.0)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.font_family, String::new(), "Theme font");
                            for family in families {
                                if ui.selectable_value(&mut self.font_family, family.clone(), &family).clicked() {
                                    request_selected_desktop_font(&family);
                                }
                            }
                        });
                });
                ui.small("Tahoe Khmer fonts are loaded into DeckCraft's real font engine. Autofit Shrink keeps long Khmer verses inside the text box.");

                ui.separator();
                let selected = self.selected_verses();
                let group_count = self.group_verses(&selected).len();
                ui.horizontal(|ui| {
                    ui.strong(format!("{} verse{}", selected.len(), if selected.len() == 1 { "" } else { "s" }));
                    ui.label(format!("→ {group_count} slide{}", if group_count == 1 { "" } else { "s" }));
                });

                egui::ScrollArea::vertical().max_height(175.0).show(ui, |ui| {
                    if selected.is_empty() {
                        ui.weak("No verses selected.");
                    } else {
                        for verse in selected.iter().take(12) {
                            ui.label(format!("{}  {}", verse.number, verse.text));
                        }
                        if selected.len() > 12 {
                            ui.weak(format!("…and {} more", selected.len() - 12));
                        }
                    }
                });

                if !self.status.is_empty() {
                    ui.separator();
                    ui.label(&self.status);
                }

                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button("Generate Slides").clicked() {
                        match app.grouped_undo("Generate Bible slides", |app| self.generate(app)) {
                            Ok(n) => {
                                self.status = format!("Generated {n} Bible slide{}.", if n == 1 { "" } else { "s" });
                                app.notify(self.status.clone());
                            }
                            Err(e) => {
                                self.status = e.clone();
                                app.notify(e);
                            }
                        }
                    }
                    if ui.button("Select whole chapter").clicked() {
                        let n = self.current_verses().len().max(1);
                        self.verse_start = 1;
                        self.verse_end = n;
                    }
                    if ui.button("Close").clicked() {
                        self.open = false;
                    }
                });
            });
        self.open = open && self.open;
    }

    fn poll_book_load(&mut self) {
        let pending = self.pending_book.borrow_mut().take();
        let Some((id, result)) = pending else { return };
        if self.loading_id == id {
            self.loading_id.clear();
        }
        match result.and_then(|raw| parse_bible_book(&id, &raw)) {
            Ok(book) => {
                self.loaded_id = id;
                self.loaded_book = Some(book);
                self.chapter = 1;
                self.verse_start = 1;
                self.verse_end = 1;
                self.status.clear();
            }
            Err(e) => {
                self.loaded_book = None;
                self.loaded_id.clear();
                self.status = e;
            }
        }
    }

    fn ensure_book_loaded(&mut self, ctx: &egui::Context) {
        let Some((id, _, _)) = bible_data::BOOKS.get(self.book_index).copied() else { return };
        if self.loaded_id == id && self.loaded_book.is_some() {
            return;
        }
        if self.loading_id == id {
            return;
        }
        self.loading_id = id.to_string();
        self.status = format!("Loading {id} from Tahoe Bible data…");
        let pending = self.pending_book.clone();
        let ctx = ctx.clone();
        let id_owned = id.to_string();
        wasm_bindgen_futures::spawn_local(async move {
            let result = fetch_bible_book_text(&id_owned).await;
            *pending.borrow_mut() = Some((id_owned, result));
            ctx.request_repaint();
        });
    }

    fn current_verses(&self) -> &[BibleVerse] {
        self.loaded_book
            .as_ref()
            .and_then(|b| b.chapters.get(self.chapter.saturating_sub(1)))
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    fn selected_verses(&self) -> Vec<BibleVerse> {
        let verses = self.current_verses();
        if verses.is_empty() { return Vec::new(); }
        let start = self.verse_start.max(1).min(verses.len());
        let end = self.verse_end.max(start).min(verses.len());
        verses[start - 1..end].to_vec()
    }

    fn group_verses(&self, verses: &[BibleVerse]) -> Vec<Vec<BibleVerse>> {
        match self.group_mode {
            BibleGroupMode::One => verses.chunks(1).map(<[BibleVerse]>::to_vec).collect(),
            BibleGroupMode::Two => verses.chunks(2).map(<[BibleVerse]>::to_vec).collect(),
            BibleGroupMode::Three => verses.chunks(3).map(<[BibleVerse]>::to_vec).collect(),
            BibleGroupMode::BestFit => smart_bible_groups(verses),
        }
    }

    fn generate(&self, app: &mut SlideApp) -> Result<usize, String> {
        let selected = self.selected_verses();
        if selected.is_empty() {
            return Err("Choose at least one verse.".into());
        }
        let book = self.loaded_book.as_ref().ok_or_else(|| "Bible book is not loaded.".to_string())?;
        let groups = self.group_verses(&selected);
        if groups.is_empty() {
            return Err("No Bible slides to generate.".into());
        }

        let first = selected.first().map_or(1, |v| v.number);
        let last = selected.last().map_or(first, |v| v.number);
        let mut made = 0usize;

        if self.title_slide {
            app.run("slide.new", json!({"layout": "blank"}))?;
            let title = if first == last {
                format!("{} {}:{}", book.name, self.chapter, first)
            } else {
                format!("{} {}:{}–{}", book.name, self.chapter, first, last)
            };
            app.run("insert.textBox", json!({"rect": [80.0, 135.0, 800.0, 250.0], "text": title}))?;
            self.apply_text_style(app, 40.0, true)?;
            made += 1;
        }

        let passage_reference = bible_reference(&book.name, self.chapter, first, last, self.number_style);
        for (group_index, group) in groups.into_iter().enumerate() {
            app.run("slide.new", json!({"layout": "blank"}))?;
            let has_heading = group_index == 0 && self.include_reference;
            app.run("slide.rename", json!({"name": format!("Bible · {passage_reference}")}))?;
            let body = group.iter().map(|v| {
                if self.include_verse_numbers {
                    format!("{}  {}", format_bible_number(v.number,self.number_style), v.text)
                } else { v.text.clone() }
            }).collect::<Vec<_>>().join("\n\n");
            if has_heading {
                app.run("insert.textBox", json!({"rect": [12.0, 18.0, 936.0, 86.4], "text": passage_reference}))?;
                self.apply_text_style(app, 44.0, false)?;
                if deckcraft_fonts::FontDb::global().has_family(BIBLE_BOLD_FONT) {app.run("format.font", json!({"family": BIBLE_BOLD_FONT}))?;}
                app.run("format.bold", json!({"on": true}))?;
                app.run("insert.textBox", json!({"rect": [22.8, 114.0, 914.4, 410.0], "text": body}))?;
                self.apply_text_style(app, 38.0, false)?;
            } else {
                app.run("insert.textBox", json!({"rect": [22.8, 12.0, 914.4, 489.6], "text": body}))?;
                self.apply_text_style(app, 40.0, false)?;
            }
            app.run("format.autofit", json!({"mode": "shrink"}))?;
            quick_format::generated(app,self.include_verse_numbers,selected.len()==1)?;
            made += 1;
        }
        Ok(made)
    }

    fn apply_text_style(&self, app: &mut SlideApp, size: f32, middle: bool) -> Result<(), String> {
        if !self.font_family.trim().is_empty() {
            app.run("format.font", json!({"family": self.font_family.trim()}))?;
        }
        app.run("format.size", json!({"size": size}))?;
        app.run("format.alignCenter", json!({}))?;
        app.run("format.lineSpacing", json!({"lines": 1.5}))?;
        app.run("format.anchor", json!({"anchor": if middle { "middle" } else { "top" }}))?;
        Ok(())
    }
}


#[derive(Clone)]
struct SmartBibleRef {
    book_id: String,
    book_name: String,
    chapter: usize,
    verse_start: usize,
    verse_end: usize,
}

enum SmartToken {
    Heading(String),
    Title(String),
    Bible(SmartBibleRef),
    Text(String),
}

enum SmartSlide {
    Title(String),
    Bible { book_name: String, chapter: usize, verse_start: usize, verse_end: usize, first_group: bool, verses: Vec<BibleVerse> },
    Text(String),
}

struct SmartGenerator {
    open: bool,
    input: String,
    status: String,
    running: bool,
    font_family: String,
    number_style: VerseNumberStyle,
    remote_add: bool,
    live_guard: bool,
    pending: Rc<RefCell<Option<Result<(bool, bool, u64, String, String, VerseNumberStyle, Vec<SmartSlide>), String>>>>,
}

impl Default for SmartGenerator {
    fn default() -> Self {
        Self {
            open: false,
            input: String::new(),
            status: String::new(),
            running: false,
            font_family: BIBLE_DEFAULT_FONT.into(),
            number_style: VerseNumberStyle::Khmer,
            remote_add: false,
            live_guard: false,
            pending: Rc::new(RefCell::new(None)),
        }
    }
}

fn smart_outline_button(label: &str, accent: bool) -> egui::Button<'_> {
    let orange = egui::Color32::from_rgb(214, 91, 38);
    egui::Button::new(egui::RichText::new(label)
        .color(if accent { orange } else { egui::Color32::from_rgb(52, 56, 64) }))
        .fill(if accent { egui::Color32::from_rgb(255, 247, 242) } else { egui::Color32::WHITE })
        .stroke(egui::Stroke::new(1.0, if accent { orange } else { egui::Color32::from_rgb(199, 203, 209) }))
        .corner_radius(6.0)
        .min_size(egui::vec2(0.0, 28.0))
}

fn smart_status_is_actionable(status: &str) -> bool {
    !(status.is_empty() || status.starts_with("Generated ") || status.starts_with("Added ")
        || status.starts_with("Expanded recognized book abbreviations"))
}

impl SmartGenerator {
    fn ui(&mut self, ctx: &egui::Context, app: &mut SlideApp) {
        self.poll(ctx, app);
        let first_slide = app.session.active().is_some_and(|d| d.selection.slide == 0);
        if first_slide && app.show.is_none() && !self.open && !self.running {
            self.restore_from_first_slide(app);
        }
        if !self.open {
            remove_native_smart_input();
            return;
        }

        let mut open = self.open;
        egui::Window::new("Smart Generate")
            .id(egui::Id::new("deckcraft_smart_generator"))
            .open(&mut open)
            .default_width(510.0_f32.min((ctx.content_rect().width() - 32.0).max(260.0)))
            .min_width(340.0_f32.min((ctx.content_rect().width() - 32.0).max(260.0)))
            .default_pos(ctx.content_rect().center() - egui::vec2(255.0, 205.0))
            .order(egui::Order::Foreground)
            .movable(true)
            .resizable(true)
            .collapsible(false)
            .frame(egui::Frame::NONE
                .fill(egui::Color32::WHITE)
                .corner_radius(egui::CornerRadius::same(11))
                .inner_margin(egui::Margin::symmetric(12, 10))
                .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(221, 225, 230)))
                .shadow(egui::Shadow {
                    offset: [0, 12], blur: 32, spread: 0,
                    color: egui::Color32::from_black_alpha(35),
                }))
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing = egui::vec2(6.0, 5.0);
                ui.spacing_mut().interact_size.y = 27.0;
                ui.visuals_mut().override_text_color = Some(egui::Color32::from_rgb(44, 48, 55));
                // Native browser textarea: Chrome/Safari shape Khmer combining marks,
                // line wrapping and cursor clusters correctly; egui's glyph-by-glyph
                // TextEdit does not. Sync the text into the existing Smart Generate source.
                let (input_rect, _) = ui.allocate_exact_size(
                    egui::vec2(ui.available_width().max(100.0), (ctx.content_rect().height() - 180.0).clamp(70.0, 260.0)),
                    egui::Sense::hover(),
                );
                sync_native_smart_input(ctx, input_rect, &mut self.input);
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    if ui.add(smart_outline_button("Paste", false)).on_hover_text("Paste from the clipboard into Smart Generate").clicked() {
                        paste_generator_input("tahoe-smart-khmer-input");
                    }
                    if ui.add(smart_outline_button("Sample", false)).clicked() {
                        self.input = smart_sample().to_string();
                        set_native_smart_input(&self.input);
                    }
                    if ui.add(smart_outline_button("Repair Refs", false)).clicked() {
                        self.input = expand_smart_refs(&self.input);
                        // The native Khmer textarea otherwise sends the old value back
                        // on the next egui frame and silently undoes the repair.
                        set_native_smart_input(&self.input);
                        self.status = "Expanded recognized book abbreviations and normalized Bible references.".into();
                    }
                    let can_replace = !self.running && !self.live_guard && !self.remote_add;
                    if ui.add_enabled(can_replace, smart_outline_button("Append", false)).clicked() {
                        self.request(ctx, app, false, false);
                    }
                    if ui.add_enabled(can_replace, smart_outline_button("Generate & Replace", false)).clicked() {
                        self.request(ctx, app, true, false);
                    }
                });
                let add_width = ui.available_width().max(80.0);
                if ui.add_enabled(!self.running, smart_outline_button("+ Add Bible", true)
                    .min_size(egui::vec2(add_width, 30.0)))
                    .on_hover_text("Append only new Bible slides; preserve existing slides and the hidden source.").clicked() {
                    self.request(ctx, app, false, true);
                }
                // Keep actionable feedback, not persistent explanatory or success copy.
                if self.running {
                    ui.small("Preparing slides…");
                } else if smart_status_is_actionable(&self.status) {
                    ui.colored_label(egui::Color32::from_rgb(166, 48, 32), &self.status);
                }
            });
        self.open = open;
        if !self.open { remove_native_smart_input(); }
    }

    fn restore_from_first_slide(&mut self, app: &SlideApp) {
        if !self.input.trim().is_empty() {
            return;
        }
        let Some(st) = app.session.active() else { return };
        let Some(slide) = st.doc.slides.first() else { return };
        if slide.name != "✦ Smart Generate Input" {
            return;
        }
        let saved = text_body_plain(&slide.notes);
        if !saved.trim().is_empty() {
            self.input = saved;
        }
    }

    fn request(&mut self, ctx: &egui::Context, app: &SlideApp, replace: bool, add_only: bool) {
        if self.input.trim().is_empty() {
            self.status = "Paste Bible references or text first.".into();
            return;
        }
        if self.remote_add {
            if !add_only { return; }
            let payload = json!({"input":self.input, "font":self.font_family, "number":self.number_style.label()});
            self.running = true;
            self.status = "Preparing Bible slides in the main editor…".into();
            post_parent_live("smart-add", &payload.to_string(), "", 0);
            return;
        }
        let Some(uid) = app.session.active().map(|d| d.uid) else { self.status = "Open a presentation first.".into(); return; };
        let text = self.input.clone();
        let font = self.font_family.clone();
        let number_style = self.number_style;
        let pending = self.pending.clone();
        let ctx = ctx.clone();
        self.running = true;
        self.status = "Preparing slides…".into();
        wasm_bindgen_futures::spawn_local(async move {
            let result = build_smart_slides(&text).await.and_then(|slides| {
                if add_only && slides.iter().any(|s| !matches!(s, SmartSlide::Bible { .. })) {
                    return Err("Add Bible accepts Bible references only. Remove unrecognized lines or use Repair Refs.".into());
                }
                Ok((replace, add_only, uid, text, font, number_style, slides))
            });
            *pending.borrow_mut() = Some(result);
            ctx.request_repaint();
        });
    }

    fn poll(&mut self, ctx: &egui::Context, app: &mut SlideApp) {
        let pending = self.pending.borrow_mut().take();
        let Some(result) = pending else { return };
        self.running = false;
        match result {
            Ok((replace, add_only, uid, source, font, number_style, slides)) => {
                if !app.session.active().is_some_and(|d| d.uid == uid) {
                    self.status = "Presentation changed; no slides were added.".into(); return;
                }
                if replace && (self.live_guard || app.show.is_some()) {
                    self.status = "End the presentation before replacing slides.".into(); return;
                }
                let selected = app.session.active().map(|d| d.selection.slide).unwrap_or(0);
                let result = if add_only {
                    app.grouped_undo("Add Bible", |app| apply_smart_slides(app, &slides, false, true, &source, &font, number_style))
                } else { apply_smart_slides(app, &slides, replace, false, &source, &font, number_style) };
                match result {
                Ok(n) => {
                    if add_only {
                        let _ = app.run("slide.go", json!({"index":selected}));
                        if let Some(doc) = app.session.active().map(|d| d.doc.clone()) {
                            let now = ctx.input(|i| i.time);
                            if let Some(show) = app.show.as_mut() { show.invalidate_live_edit(&doc, now); }
                        }
                        if let Some(index) = app.show.as_ref().map(|s| s.state.slide) {
                            let name = app.session.active().map(|d| format!("{}.deckcraft", d.title())).unwrap_or_else(|| "Presentation.deckcraft".into());
                            if let Ok(v) = app.run("file.saveBytes", json!({"format":"deckcraft"})) {
                                if let Some(data) = v.get("data").and_then(serde_json::Value::as_str) { post_parent_presentation("data", data, index, &name); }
                            }
                        }
                        self.status = format!("Added {n} Bible slide(s). Existing slides and formatting preserved.");
                    } else { self.status = format!("Generated {n} slide{}. Slide 0 remains the hidden Smart Generate input.", if n == 1 { "" } else { "s" }); }
                    app.notify(self.status.clone());
                }
                Err(e) => {
                    self.status = e.clone();
                    app.notify(e);
                }
                }
            },
            Err(e) => {
                self.status = e.clone();
                app.notify(e);
            }
        }
    }
}

/// Paste directly into the native generator textarea on desktop and in web.
fn paste_generator_input(id: &str) {
    let Some(win) = web_sys::window() else { return };
    let Ok(value) = js_sys::Reflect::get(win.as_ref(), &"tahoeGeneratorPaste".into()) else { return };
    let Ok(func) = value.dyn_into::<js_sys::Function>() else { return };
    let _ = func.call1(&wasm_bindgen::JsValue::NULL, &id.into());
}

/// Native DOM editing is essential for accurate Khmer shaping and line breaks.
fn remove_native_smart_input() {
    let Some(document) = web_sys::window().and_then(|w| w.document()) else { return };
    if let Some(node) = document.get_element_by_id("tahoe-smart-khmer-input") { node.remove(); }
}
/// Keep programmatic edits (Sample / Repair Refs) and the native Khmer input in sync.
fn set_native_smart_input(text: &str) {
    let area = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.get_element_by_id("tahoe-smart-khmer-input"))
        .and_then(|el| el.dyn_into::<web_sys::HtmlTextAreaElement>().ok());
    if let Some(area) = area {
        if area.value() != text { area.set_value(text); }
    }
}
fn sync_native_smart_input(ctx: &egui::Context, rect: egui::Rect, text: &mut String) {
    let Some(window) = web_sys::window() else { return };
    let Some(document) = window.document() else { return };
    if document.get_element_by_id("tahoe-smart-khmer-font").is_none() {
        if let Ok(style) = document.create_element("style") {
            style.set_id("tahoe-smart-khmer-font");
            style.set_text_content(Some("@font-face{font-family:'Tahoe Smart Battambang';src:url('../../assets/fonts/khmer-os/KhmerOSbattambang.ttf') format('truetype');font-weight:400;font-display:swap;}"));
            if let Some(head) = document.head() { let _ = head.append_child(&style); }
        }
    }
    let canvas = document.get_element_by_id(CANVAS_ID);
    let Some(canvas) = canvas else { return };
    let screen = ctx.content_rect();
    let bounds = canvas.get_bounding_client_rect();
    let sx = bounds.width() / f64::from(screen.width().max(1.0));
    let sy = bounds.height() / f64::from(screen.height().max(1.0));
    let left = bounds.left() + f64::from(rect.left()) * sx;
    let top = bounds.top() + f64::from(rect.top()) * sy;
    let width = f64::from(rect.width()) * sx;
    let height = f64::from(rect.height()) * sy;

    let el = if let Some(el) = document.get_element_by_id("tahoe-smart-khmer-input") {
        el
    } else {
        let Ok(el) = document.create_element("textarea") else { return };
        el.set_id("tahoe-smart-khmer-input");
        let _ = el.set_attribute("spellcheck","false");
        let _ = el.set_attribute("aria-label","Smart Generate Bible program text");
        if let Ok(area) = el.clone().dyn_into::<web_sys::HtmlTextAreaElement>() {
            area.set_value(text);
        }
        if let Some(body) = document.body() { let _ = body.append_child(&el); }
        el
    };
    let css = format!(
        "position:fixed;z-index:2147482000;left:{left:.1}px;top:{top:.1}px;width:{width:.1}px;height:{height:.1}px;box-sizing:border-box;resize:none;padding:9px 12px;border:1px solid #b9bec5;border-radius:6px;background:white;color:#202020;font-family:'Tahoe Smart Battambang','Khmer OS Battambang',sans-serif;font-size:19px;line-height:1.75;direction:ltr;text-align:left;unicode-bidi:plaintext;white-space:pre-wrap;overflow-wrap:break-word;overflow-y:auto;outline-offset:-2px;"
    );
    let _ = el.set_attribute("style",&css);
    if let Ok(area) = el.dyn_into::<web_sys::HtmlTextAreaElement>() {
        let current = area.value();
        if *text != current { *text = current; }
    }
}

fn smart_sample() -> &'static str {
    "ព្រះបន្ទូលម៉ោង5:30\nរ៉ូម2:1-16\n1កូរិនថូស13:4\n1ពេត្រុស4:8\nលូកា6:31\n\nព្រះបន្ទូលម៉ោង9:30\nចំណងជើង: ការថ្វាយដែលមានតម្លៃ\nម៉ាកុស14:1-9\nម៉ាកុស12:41-44\n2សាំយ៉ូអែល24:18-25\n\nការសំរេចចិត្តអនុវត្តន៏តាមព្រះបន្ទូល\nតើមាន (ដបប្រេងក្រអូប) អ្វីខ្លះនៅក្នុងជីវិតរបស់អ្នក\nដូចជា (ចិត្តគំនិត ពេលវេលា ទំនាក់ទំនង ឬទ្រព្យ សម្បត្តិ) ដែលព្រះអម្ចាស់ចង់ឱ្យអ្នកបំបែក ដើម្បីថ្វាយ និងលើកតម្កើងទ្រង់?"
}

fn khmer_digit(c: char) -> char {
    match c {
        '០' => '0', '១' => '1', '២' => '2', '៣' => '3', '៤' => '4',
        '៥' => '5', '៦' => '6', '៧' => '7', '៨' => '8', '៩' => '9',
        _ => c,
    }
}

fn normalize_digits(s: &str) -> String {
    s.chars().map(khmer_digit).collect()
}

fn repair_smart_refs(s: &str) -> String {
    let normalized = normalize_digits(s).replace('៖', ":").replace('–', "-").replace('—', "-");
    let chars: Vec<char> = normalized.chars().collect();
    chars.iter().enumerate().map(|(i, &c)| {
        if matches!(c, ';' | '.') && chars[..i].iter().rev().find(|c| !c.is_whitespace()).is_some_and(|c| c.is_ascii_digit())
            && chars[i+1..].iter().find(|c| !c.is_whitespace()).is_some_and(|c| c.is_ascii_digit()) { ':' } else { c }
    }).collect()
}

fn normalize_book_key(s: &str) -> String {
    normalize_digits(s)
        .chars()
        .filter(|c| !matches!(*c, ' ' | '\t' | '\u{200b}' | '\u{200c}' | '\u{200d}' | '-' | '_' | '.' | '៖' | ':'))
        .collect::<String>()
        .replace("ទី", "")
        .replace("យ៉ូ", "យូ")
        .to_lowercase()
}

/// Canonical Bible1954 book names put their numbers at the end ("... ទី ១"),
/// while service programs usually put the number first ("1សាំយ៉ូ...").
/// Normalize both to the same internal key without changing saved Bible data.
fn numbered_book_key(raw: &str) -> String {
    let key = normalize_book_key(raw);
    if let Some(digit) = key.chars().last().filter(|c| matches!(c, '1' | '2' | '3')) {
        let base = key.strip_suffix(digit).unwrap_or(&key);
        if !base.is_empty() && !base.chars().next().is_some_and(|c| c.is_ascii_digit()) {
            return format!("{digit}{base}");
        }
    }
    key
}

fn book_edit_distance(a: &str, b: &str) -> usize {
    // Damerau-Levenshtein (adjacent transpositions included), bounded to short book names.
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut d = vec![vec![0usize; b.len()+1]; a.len()+1];
    for i in 0..=a.len() { d[i][0] = i; }
    for j in 0..=b.len() { d[0][j] = j; }
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let cost = usize::from(a[i-1] != b[j-1]);
            let mut v = (d[i-1][j]+1).min(d[i][j-1]+1).min(d[i-1][j-1]+cost);
            if i>1 && j>1 && a[i-1]==b[j-2] && a[i-2]==b[j-1] {
                v = v.min(d[i-2][j-2]+1);
            }
            d[i][j] = v;
        }
    }
    d[a.len()][b.len()]
}

fn smart_book_candidates(raw: &str) -> Vec<(&'static str, &'static str, usize)> {
    let needle = numbered_book_key(raw);
    if needle.is_ascii() {
        return smart_english::candidates(&needle).into_iter().filter_map(|(chosen,_,score)| bible_data::BOOKS.iter().find(|(id,_,_)| *id==chosen).map(|(id,name,_)| (*id,*name,score))).collect();
    }
    let mut matches: Vec<_> = bible_data::BOOKS.iter().filter_map(|(id,name,_)| {
        let canon = numbered_book_key(name);
        // Keep numbered books distinct: don't guess a missing 1/2/3 prefix.
        let prefix_a = needle.chars().next().filter(|c| c.is_ascii_digit());
        let prefix_b = canon.chars().next().filter(|c| c.is_ascii_digit());
        if prefix_a != prefix_b { return None; }
        let distance = book_edit_distance(&needle, &canon);
        let limit = if canon.chars().count() >= 9 { 2 } else { 1 };
        (distance <= limit).then_some((*id,*name,distance))
    }).collect();
    matches.sort_by_key(|(_,_,d)| *d);
    matches
}

fn resolve_smart_book(raw: &str) -> Option<(&'static str, &'static str)> {
    let needle = numbered_book_key(raw);
    if needle.is_ascii() {
        return smart_english::resolve(&needle).and_then(|chosen| bible_data::BOOKS.iter().find(|(id,_,_)| *id==chosen).map(|(id,name,_)| (*id,*name)));
    }
    // Known spelling variants, matched before unique-prefix or fuzzy lookup.
    // The resulting ID and book title always come from the original 66-book catalog.
    let alias = match needle.as_str() {
        "អេភេសូរ" | "អេភេស" => Some("EPH"),
        "ទំនុកតំកើង" => Some("PSA"),
        _ => None,
    };
    if let Some(id) = alias {
        if let Some((id, name, _)) = bible_data::BOOKS.iter().find(|(book_id, _, _)| *book_id == id) {
            return Some((*id, *name));
        }
    }
    // Exact full name, standard book ID, or alternative placement of 1/2/3.
    for (id, name, _) in bible_data::BOOKS {
        if needle.eq_ignore_ascii_case(id) || needle == numbered_book_key(name) {
            return Some((*id, *name));
        }
    }
    // Church shorthand: accept a sufficiently long, unambiguous beginning of a
    // canonical book title. Keep the numeric prefix: 1 Samuel is NEVER 2 Samuel.
    if needle.chars().filter(|c| !c.is_ascii_digit()).count() >= 4 {
        let mut prefix_matches = bible_data::BOOKS.iter().filter(|(_, name, _)| {
            numbered_book_key(name).starts_with(&needle)
        });
        if let Some((id, name, _)) = prefix_matches.next() {
            if prefix_matches.next().is_none() {
                return Some((*id, *name));
            }
            // Multiple prefix matches mean the abbreviation is ambiguous.
            return None;
        }
    }
    // Fuzzy matching is deliberately conservative; ties are never auto-corrected.
    let candidates = smart_book_candidates(raw);
    if let Some((id, name, distance)) = candidates.first().copied() {
        if !candidates.iter().skip(1).any(|(_,_,other)| *other == distance) {
            return Some((id, name));
        }
    }
    None
}

/// Use the catalog title for display, moving "ទី ១/២/៣" to the front for
/// church-program shorthand. Internal book IDs and verse content are unchanged.
fn display_smart_book_name(id: &str, name: &str) -> String {
    if let Some(first) = id.chars().next().filter(|c| matches!(c, '1' | '2' | '3')) {
        let base = name.split_once("ទី").map_or(name, |(base, _)| base)
            .trim_matches(|c: char| c.is_whitespace() || matches!(c, '_' | '\u{200b}' | '\u{200c}' | '\u{200d}'));
        if !base.is_empty() {
            return format!("{first}{base}");
        }
    }
    name.to_owned()
}

/// Repair Refs now expands recognized abbreviations as well as Khmer digits and
/// verse-range punctuation. Non-reference lines, including headings, are preserved.
fn expand_smart_refs(input: &str) -> String {
    smart_reference_lines(input).iter().map(|original| {
        let cleaned = repair_smart_refs(original);
        let Some(reference) = parse_smart_bible_ref(&cleaned) else { return cleaned };
        let book = display_smart_book_name(&reference.book_id, &reference.book_name);
        let passage = if reference.verse_start == reference.verse_end {
            reference.verse_start.to_string()
        } else {
            format!("{}-{}", reference.verse_start, reference.verse_end)
        };
        format!("{book}{}:{passage}", reference.chapter)
    }).collect::<Vec<_>>().join("\n")
}

fn parse_smart_bible_ref(line: &str) -> Option<SmartBibleRef> {
    let cleaned = repair_smart_refs(line.trim());
    let colon = cleaned.rfind(':')?;
    let left = cleaned[..colon].trim();
    let right = cleaned[colon + 1..].trim();
    if left.is_empty() || right.is_empty() {
        return None;
    }
    let mut chapter_at = left.len();
    let mut saw_digit = false;
    for (idx, ch) in left.char_indices().rev() {
        if ch.is_ascii_digit() {
            saw_digit = true;
            chapter_at = idx;
        } else if saw_digit {
            break;
        } else if !ch.is_whitespace() {
            return None;
        }
    }
    if !saw_digit {
        return None;
    }
    let chapter: usize = left[chapter_at..].trim().parse().ok()?;
    let book_raw = left[..chapter_at].trim();
    let (book_id, book_name) = resolve_smart_book(book_raw)?;
    let mut parts = right.splitn(2, '-');
    let verse_start: usize = parts.next()?.trim().parse().ok()?;
    let verse_end: usize = match parts.next() { Some(x) => x.trim().parse().ok()?, None => verse_start };
    if chapter == 0 || verse_start == 0 || verse_end < verse_start { return None; }
    Some(SmartBibleRef {
        book_id: book_id.to_string(),
        book_name: book_name.to_string(),
        chapter,
        verse_start,
        verse_end,
    })
}

// Program times like ព្រះបន្ទូលម៉ោង5:30 are headings, never chapter:verse refs.
fn is_service_time_heading(line: &str) -> bool {
    let compact: String = normalize_digits(line).chars()
        .filter(|c| !c.is_whitespace() && !matches!(c, '\u{200b}' | '\u{200c}' | '\u{200d}'))
        .collect();
    if compact.contains("ម៉ោង") && compact.contains("ព្រះបន្ទូល") { return true; }
    // General service schedule labels (not Bible book names).
    ["ម៉ោង", "ពេល", "កម្មវិធី", "ថ្វាយបង្គំ"].iter()
        .any(|word| compact.contains(word) && compact.chars().any(|c| c.is_ascii_digit()) && compact.contains(':'))
}

// Shared line normalization for Smart Generate, Repair Refs and Search Address.
fn smart_reference_lines(input: &str) -> Vec<String> {
    let mut result = Vec::new();
    for raw in input.lines() {
        let line = raw.trim();
        if is_service_time_heading(line) || line.starts_with("ចំណងជើង") || !line.contains(',') {
            result.push(line.to_owned());
            continue;
        }
        let mut group = Vec::new();
        let mut previous: Option<SmartBibleRef> = None;
        let mut valid = true;
        for part in line.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            let cleaned = repair_smart_refs(part);
            let parsed = parse_smart_bible_ref(&cleaned).or_else(|| {
                let p = previous.as_ref()?;
                if !cleaned.chars().all(|c| c.is_ascii_digit() || c == '-' || c.is_whitespace()) { return None; }
                parse_smart_bible_ref(&format!("{} {}:{}", p.book_id, p.chapter, cleaned))
            });
            if let Some(r) = parsed {
                group.push(format!("{} {}:{}-{}", r.book_id, r.chapter, r.verse_start, r.verse_end));
                previous = Some(r);
            } else { valid = false; break; }
        }
        if valid && !group.is_empty() { result.extend(group); } else { result.push(line.to_owned()); }
    }
    result
}

fn scripture_suggestions(input:&str)->String {
    let cleaned = repair_smart_refs(input.trim());
    if cleaned.is_empty() || cleaned.chars().count()>100 { return "[]".into(); }
    // Preserve a chapter/verse suffix while completing the book name.
    let mut book=cleaned.as_str();let mut suffix="";
    if let Some(r)=parse_smart_bible_ref(&cleaned){
        let en=smart_english::ENGLISH.iter().find(|(id,_)| *id==r.book_id.as_str()).map(|x|x.1).unwrap_or(r.book_name.as_str());
        let passage=if r.verse_start==r.verse_end{format!("{}:{}",r.chapter,r.verse_start)}else{format!("{}:{}-{}",r.chapter,r.verse_start,r.verse_end)};
        return json!([{"id":r.book_id,"name":r.book_name,"en":en,"suffix":passage}]).to_string();
    }
    // For a partial address split at the first digit after book letters.
    if resolve_smart_book(book).is_none() {
        let mut letters=false;
        for (i,ch) in cleaned.char_indices(){
            if ch.is_alphabetic() || ('ក'..='៿').contains(&ch) && !ch.is_ascii_digit(){letters=true;}
            if letters&&ch.is_ascii_digit(){
                let tail=&cleaned[i..];
                if tail.chars().all(|x|x.is_ascii_digit()||matches!(x,':'|'-'|' ')) {book=cleaned[..i].trim();suffix=tail.trim();break;}
            }
        }
    }
    let needle=numbered_book_key(book);
    if needle.is_empty() { return "[]".into(); }
    let mut matches:Vec<(&str,&str,usize)>=Vec::new();
    if needle.is_ascii(){
        for (id,_,score) in smart_english::candidates(&needle){
            if let Some((_,name,_))=bible_data::BOOKS.iter().find(|(code,_,_)| *code==id){matches.push((id,*name,score));}
        }
    }else{
        for &(id,name,_) in bible_data::BOOKS{
            let n=numbered_book_key(name);
            if n==needle{matches.push((id,name,0));}
            else if n.starts_with(&needle)||n.trim_start_matches(|c:char|c.is_ascii_digit()).starts_with(&needle){matches.push((id,name,1));}
        }
        if matches.is_empty(){matches=smart_book_candidates(book);}
    }
    matches.sort_by_key(|x|x.2);
    let rows=matches.into_iter().take(12).map(|(id,name,_)|{
        let en=smart_english::ENGLISH.iter().find(|(code,_)| *code==id).map(|x|x.1).unwrap_or(name);
        json!({"id":id,"name":name,"en":en,"suffix":suffix})
    }).collect::<Vec<_>>();
    json!(rows).to_string()
}

fn scripture_address_plan(input: &str) -> String {
    let mut rows = Vec::new();
    for line in smart_reference_lines(input) {
        let line = line.trim();
        if line.is_empty() || line == "." { continue; }
        if is_service_time_heading(line) || line.starts_with("ចំណងជើង") {
            rows.push(json!({"kind":"heading","text":line})); continue;
        }
        if let Some(r) = parse_smart_bible_ref(line) {
            rows.push(json!({"kind":"ref","id":r.book_id,"name":r.book_name,"chapter":r.chapter,"start":r.verse_start,"end":r.verse_end})); continue;
        }
        let cleaned = repair_smart_refs(line);
        if !cleaned.contains(':') {
            // Exact book names take precedence over a trailing chapter digit.
            if let Some((id,name,_)) = bible_data::BOOKS.iter().find(|(id,name,_)| cleaned.eq_ignore_ascii_case(id) || numbered_book_key(&cleaned)==numbered_book_key(name) || smart_english::ENGLISH.iter().any(|(code,en)| code==id && cleaned.eq_ignore_ascii_case(en))) {
                rows.push(json!({"kind":"book","id":id,"name":name})); continue;
            }
            let split = cleaned.trim_end_matches(|c:char| c.is_ascii_digit()).len();
            if split < cleaned.len() {
                if let (Some((id,name)),Ok(chapter)) = (resolve_smart_book(cleaned[..split].trim()),cleaned[split..].parse::<usize>()) {
                    if chapter > 0 { rows.push(json!({"kind":"chapter","id":id,"name":name,"chapter":chapter})); continue; }
                }
            } else if let Some((id,name)) = resolve_smart_book(&cleaned) {
                rows.push(json!({"kind":"book","id":id,"name":name})); continue;
            }
        }
        let options:serde_json::Value = serde_json::from_str(&scripture_suggestions(line)).unwrap_or(json!([]));
        if options.as_array().is_some_and(|a| !a.is_empty()) { rows.push(json!({"kind":"choices","text":line,"options":options})); }
        else { rows.push(json!({"kind":"warning","text":format!("Unrecognized or ambiguous reference: {line}")})); }
    }
    serde_json::Value::Array(rows).to_string()
}

fn parse_smart_tokens(input: &str) -> Result<Vec<SmartToken>, String> {
    let mut out = Vec::new();
    let mut text = Vec::<String>::new();
    let flush = |out: &mut Vec<SmartToken>, text: &mut Vec<String>| {
        if !text.is_empty() {
            let joined = text.join("\n").trim().to_string();
            if !joined.is_empty() {
                out.push(SmartToken::Text(joined));
            }
            text.clear();
        }
    };
    for raw in smart_reference_lines(input) {
        let line = raw.trim();
        if line.is_empty() || line == "." {
            flush(&mut out, &mut text);
            continue;
        }
        if is_service_time_heading(line) {
            flush(&mut out, &mut text);
            out.push(SmartToken::Heading(line.to_string()));
            continue;
        }
        if let Some(rest) = line.strip_prefix("ចំណងជើង") {
            flush(&mut out, &mut text);
            let title = rest.trim_start_matches(|c: char| matches!(c, ':' | '៖' | ' ' | '-')).trim();
            if !title.is_empty() {
                out.push(SmartToken::Title(title.to_string()));
            }
            continue;
        }
        if let Some(reference) = parse_smart_bible_ref(line) {
            flush(&mut out, &mut text);
            out.push(SmartToken::Bible(reference));
            continue;
        }
        // A Bible-shaped reference with an unknown book should never quietly
        // become a plain-text slide: explain the typo instead.
        let normalized = repair_smart_refs(line);
        if let Some((left, right)) = normalized.rsplit_once(':') {
            let has_chapter = left.trim_end().chars().last().is_some_and(|c| c.is_ascii_digit());
            let has_verse = right.trim().chars().next().is_some_and(|c| c.is_ascii_digit());
            let has_book_letters = left.chars().any(|c| c.is_ascii_alphabetic() || ('ក'..='៿').contains(&c));
            if has_book_letters && has_chapter && has_verse && !is_service_time_heading(line) {
                let book_text = left.trim_end_matches(|c:char| c.is_ascii_digit()).trim();
                let hints = smart_book_candidates(book_text).into_iter().take(3)
                    .map(|(_,name,_)| name.to_owned()).collect::<Vec<_>>();
                return Err(if hints.is_empty() {
                    format!("Unknown Bible reference: {line}. Check the book name and verse numbers.")
                } else {
                    format!("Uncertain Bible reference: {line}. Did you mean {}?", hints.join(" / "))
                });
            }
        }
        text.push(line.to_string());
    }
    flush(&mut out, &mut text);
    if out.is_empty() {
        return Err("No Bible references or text were recognized.".into());
    }
    Ok(out)
}

async fn build_smart_slides(input: &str) -> Result<Vec<SmartSlide>, String> {
    let tokens = parse_smart_tokens(input)?;
    let mut books: HashMap<String, BibleBook> = HashMap::new();
    let mut slides = Vec::new();
    for token in tokens {
        match token {
            SmartToken::Heading(t) | SmartToken::Title(t) => slides.push(SmartSlide::Title(t)),
            SmartToken::Text(t) => {
                for part in split_text_for_slides(&t, 340) {
                    slides.push(SmartSlide::Text(part));
                }
            }
            SmartToken::Bible(r) => {
                if !books.contains_key(&r.book_id) {
                    let raw = fetch_bible_book_text(&r.book_id).await?;
                    let book = parse_bible_book(&r.book_id, &raw)?;
                    books.insert(r.book_id.clone(), book);
                }
                let book = books.get(&r.book_id).ok_or_else(|| format!("Could not load {}.", r.book_name))?;
                let verses = book
                    .chapters
                    .get(r.chapter.saturating_sub(1))
                    .ok_or_else(|| format!("{} has no chapter {}.", r.book_name, r.chapter))?;
                if verses.is_empty() {
                    return Err(format!("{} {} has no verses.", r.book_name, r.chapter));
                }
                if r.verse_start == 0 || r.verse_end < r.verse_start || r.verse_end > verses.len() {
                    return Err(format!("Invalid verses for {} {}: {}–{}. Chapter has {} verses.",
                        r.book_name, r.chapter, r.verse_start, r.verse_end, verses.len()));
                }
                let start = r.verse_start;
                let end = r.verse_end;
                for (i,group) in smart_bible_groups(&verses[start - 1..end]).into_iter().enumerate() {
                    slides.push(SmartSlide::Bible { book_name: r.book_name.clone(), chapter: r.chapter, verse_start: start, verse_end: end, first_group: i == 0, verses: group });
                }
            }
        }
    }
    if slides.is_empty() {
        return Err("Nothing was generated from the pasted text.".into());
    }
    Ok(slides)
}

fn split_text_for_slides(text: &str, limit: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    for paragraph in text.lines().map(str::trim).filter(|p| !p.is_empty()) {
        if paragraph.chars().count() > limit {
            if !current.is_empty() {
                out.push(std::mem::take(&mut current));
            }
            let chars: Vec<char> = paragraph.chars().collect();
            for chunk in chars.chunks(limit) {
                out.push(chunk.iter().collect::<String>());
            }
            continue;
        }
        let extra = paragraph.chars().count() + if current.is_empty() { 0 } else { 2 };
        if current.chars().count() + extra > limit && !current.is_empty() {
            out.push(std::mem::take(&mut current));
        }
        if !current.is_empty() {
            current.push_str("\n\n");
        }
        current.push_str(paragraph);
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}

fn apply_smart_slides(app: &mut SlideApp, slides: &[SmartSlide], replace: bool, add_only: bool, source: &str, font: &str, number_style: VerseNumberStyle) -> Result<usize, String> {
    let len = app.session.active().map(|d| d.doc.slides.len()).unwrap_or(0);
    if len == 0 {
        app.run("file.new", json!({}))?;
    }
    if replace {
        let current_len = app.session.active().map(|d| d.doc.slides.len()).unwrap_or(1);
        for i in (1..current_len).rev() {
            app.run("slide.delete", json!({"index": i}))?;
        }
    }
    app.run("slide.go", json!({"index": if replace { 0 } else { app.session.active().map(|d| d.doc.slides.len().saturating_sub(1)).unwrap_or(0) }}))?;
    if !add_only {
        app.run("slide.rename", json!({"index": 0, "name": "✦ Smart Generate Input"}))?;
        app.run("slide.notes", json!({"index": 0, "text": source}))?;
        app.run("slide.hide", json!({"index": 0, "hidden": true}))?;
    }

    let mut made = 0usize;
    for slide in slides {
        match slide {
            SmartSlide::Title(text) => {
                let at = app.session.active().map(|d| d.doc.slides.len()).unwrap_or(0);
                app.run("slide.new", json!({"layout": "blank", "at": at}))?;
                app.run("slide.rename", json!({"name": format!("Smart · {}", text.chars().take(42).collect::<String>())}))?;
                app.run("insert.textBox", json!({"rect": [80.0, 120.0, 800.0, 300.0], "text": text}))?;
                apply_generated_style(app, font, 38.0, true)?;
                app.run("format.autofit", json!({"mode": "shrink"}))?;
            }
            SmartSlide::Text(text) => {
                let at = app.session.active().map(|d| d.doc.slides.len()).unwrap_or(0);
                app.run("slide.new", json!({"layout": "blank", "at": at}))?;
                app.run("slide.rename", json!({"name": "Smart · Application"}))?;
                app.run("insert.textBox", json!({"rect": [70.0, 55.0, 820.0, 445.0], "text": text}))?;
                apply_generated_style(app, font, 38.0, false)?;
                app.run("format.autofit", json!({"mode": "shrink"}))?;
            }
            SmartSlide::Bible { book_name, chapter, verse_start, verse_end, first_group, verses } => {
                let at = app.session.active().map(|d| d.doc.slides.len()).unwrap_or(0);
                app.run("slide.new", json!({"layout": "blank", "at": at}))?;
                let reference = bible_reference(book_name, *chapter, *verse_start, *verse_end, number_style);
                app.run("slide.rename", json!({"name": format!("Bible · {reference}")}))?;
                let body = verses.iter().map(|v| format!("{}  {}", format_bible_number(v.number, number_style), v.text)).collect::<Vec<_>>().join("\n\n");
                if *first_group {
                    app.run("insert.textBox", json!({"rect": [12.0, 18.0, 936.0, 86.4], "text": reference}))?;
                    apply_generated_style(app, font, 44.0, false)?;
                    if deckcraft_fonts::FontDb::global().has_family(BIBLE_BOLD_FONT) {app.run("format.font", json!({"family": BIBLE_BOLD_FONT}))?;}
                    app.run("format.bold", json!({"on": true}))?;
                    app.run("insert.textBox", json!({"rect": [22.8, 114.0, 914.4, 410.0], "text": body}))?;
                    apply_generated_style(app, font, 38.0, false)?;
                } else {
                    app.run("insert.textBox", json!({"rect": [22.8, 12.0, 914.4, 489.6], "text": body}))?;
                    apply_generated_style(app, font, 40.0, false)?;
                }
                app.run("format.autofit", json!({"mode": "shrink"}))?;
                quick_format::generated(app,true,verse_start==verse_end)?;
            }
        }
        made += 1;
    }
    Ok(made)
}

fn apply_generated_style(app: &mut SlideApp, font: &str, size: f32, middle: bool) -> Result<(), String> {
    if !font.trim().is_empty() && deckcraft_fonts::FontDb::global().has_family(font.trim()) {
        app.run("format.font", json!({"family": font.trim()}))?;
    }
    app.run("format.size", json!({"size": size}))?;
    app.run("format.alignCenter", json!({}))?;
    app.run("format.lineSpacing", json!({"lines": 1.5}))?;
    app.run("format.anchor", json!({"anchor": if middle { "middle" } else { "top" }}))?;
    Ok(())
}

fn text_body_plain(body: &deckcraft_engine::model::text::TextBody) -> String {
    body.paragraphs
        .iter()
        .map(|p| p.runs.iter().map(|r| r.text.as_str()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

/// A fallback for any floating canvas area, including new dialogs not yet
/// represented by a WebShell flag. Ignore background/root panels and stale
/// area rectangles: confirm that a higher layer really owns a point in the
/// overlapping region. Known modals and popup menus are handled independently.
fn inline_foreground_overlaps(ctx: &egui::Context, root_layer: egui::LayerId, rect: egui::Rect) -> bool {
    ctx.memory(|m| m.layer_ids().any(|layer| {
        if layer == root_layer || !matches!(layer.order, egui::Order::Middle | egui::Order::Foreground | egui::Order::Tooltip) {
            return false;
        }
        let Some(area) = m.area_rect(layer.id) else { return false };
        let overlap = area.intersect(rect);
        if overlap.width() <= 0.0 || overlap.height() <= 0.0 { return false; }
        m.layer_id_at(overlap.center()) == Some(layer)
    }))
}

fn sync_inline_scripture(ctx: &egui::Context, rect: Option<egui::Rect>, dark: bool, uid: u64, blocked: bool) {
    let Some(win) = web_sys::window() else { return };
    let Ok(value) = js_sys::Reflect::get(win.as_ref(), &"tahoeInlineScripture".into()) else { return };
    let Ok(func) = value.dyn_into::<js_sys::Function>() else { return };
    let Some(rect) = rect else { let _ = func.call1(&wasm_bindgen::JsValue::NULL, &wasm_bindgen::JsValue::NULL); return; };
    let Some(canvas) = win.document().and_then(|d| d.get_element_by_id(CANVAS_ID)) else { return };
    let bounds = canvas.get_bounding_client_rect();
    let screen = ctx.content_rect();
    let sx = bounds.width() / f64::from(screen.width().max(1.0));
    let sy = bounds.height() / f64::from(screen.height().max(1.0));
    let args = js_sys::Array::new();
    for n in [bounds.left() + f64::from(rect.left()) * sx, bounds.top() + f64::from(rect.top()) * sy, f64::from(rect.width()) * sx, f64::from(rect.height()) * sy] { args.push(&n.into()); }
    args.push(&dark.into());
    args.push(&uid.to_string().into());
    args.push(&blocked.into());
    let _ = func.call1(&wasm_bindgen::JsValue::NULL, &args.into());
}

fn post_scripture_parse(id: &str, plan: &str) {
    let Some(win) = web_sys::window() else { return };
    let Ok(Some(parent)) = win.parent() else { return };
    let payload = js_sys::Object::new();
    for (key,value) in [("type","tahoe-scripture-plan"),("id",id),("plan",plan)] {
        let _ = js_sys::Reflect::set(&payload, &key.into(), &value.into());
    }
    let origin = win.location().origin().unwrap_or_default();
    if id.starts_with("inline-") { let _ = win.post_message(&payload.into(), &origin); }
    else { let _ = parent.post_message(&payload.into(), &origin); }
}
fn post_scripture_result(id: &str, status: &str) {
    let Some(win) = web_sys::window() else { return };
    let Ok(Some(parent)) = win.parent() else { return };
    let payload = js_sys::Object::new();
    for (key, value) in [("type", "tahoe-scripture-result"), ("id", id), ("status", status)] {
        let _ = js_sys::Reflect::set(&payload, &key.into(), &value.into());
    }
    let origin = win.location().origin().unwrap_or_default();
    if id.starts_with("inline-") { let _ = win.post_message(&payload.into(), &origin); }
    else { let _ = parent.post_message(&payload.into(), &origin); }
}

fn post_parent_window(command: &str) {
    let Some(window) = web_sys::window() else { return };
    let Ok(Some(parent)) = window.parent() else { return };
    let payload = js_sys::Object::new();
    let _ = js_sys::Reflect::set(&payload, &wasm_bindgen::JsValue::from_str("type"), &wasm_bindgen::JsValue::from_str("tahoe-app-command"));
    let _ = js_sys::Reflect::set(&payload, &wasm_bindgen::JsValue::from_str("app"), &wasm_bindgen::JsValue::from_str("deckcraft"));
    let _ = js_sys::Reflect::set(&payload, &wasm_bindgen::JsValue::from_str("command"), &wasm_bindgen::JsValue::from_str(command));
    let _ = parent.post_message(&payload.into(), "*");
}

fn post_parent_live(action: &str, data: &str, name: &str, index: usize) {
    let Some(win) = web_sys::window() else { return };
    let Ok(Some(parent)) = win.parent() else { return };
    let payload = js_sys::Object::new();
    for (key, value) in [
        ("type", "tahoe-deckcraft-live-editor"),
        ("action", action),
        ("data", data),
        ("name", name),
        ("index", &index.to_string()),
    ] {
        let _ = js_sys::Reflect::set(&payload, &key.into(), &value.into());
    }
    let _ = parent.post_message(&payload.into(), "*");
}

fn post_parent_title_drag(phase: &str, x: f32, y: f32) {
    let Some(win) = web_sys::window() else { return };
    let Ok(Some(parent)) = win.parent() else { return };
    let payload = js_sys::Object::new();
    let _ = js_sys::Reflect::set(&payload, &"type".into(), &"tahoe-deckcraft-title-drag".into());
    let _ = js_sys::Reflect::set(&payload, &"phase".into(), &phase.into());
    let _ = js_sys::Reflect::set(&payload, &"x".into(), &js_sys::Number::from(x as f64));
    let _ = js_sys::Reflect::set(&payload, &"y".into(), &js_sys::Number::from(y as f64));
    let _ = parent.post_message(&payload.into(), "*");
}

fn post_parent_cloud_v93(action: &str, name: &str, format: &str, uid: u64, data: Option<&str>) {
    let Some(win) = web_sys::window() else { return };
    let Ok(Some(parent)) = win.parent() else { return };
    let payload = js_sys::Object::new();
    for (key, val) in [
        ("type", "tahoe-deckcraft-cloud"),
        ("action", action),
        ("name", name),
        ("format", format),
        ("uid", &uid.to_string()),
    ] {
        let _ = js_sys::Reflect::set(&payload, &key.into(), &val.into());
    }
    if let Some(data) = data {
        let _ = js_sys::Reflect::set(&payload, &"data".into(), &data.into());
    }
    let _ = parent.post_message(&payload.into(), "*");
}

/// Send same-origin presentation events to Tahoe or the popup's audience host.
fn post_parent_presentation(action: &str, data: &str, index: usize, name: &str) {
    let Some(window) = web_sys::window() else { return };
    let Ok(Some(parent)) = window.parent() else { return };
    let payload = js_sys::Object::new();
    for (key, value) in [
        ("type", "tahoe-deckcraft-audience"),
        ("action", action),
        ("index", &index.to_string()),
        ("name", name),
        ("data", data),
        ("blank", if matches!(action, "state") { name } else { "" }),
    ] {
        let _ = js_sys::Reflect::set(&payload, &key.into(), &value.into());
    }
    let _ = parent.post_message(&payload.into(), "*");
}

fn post_parent_present(active: bool) {
    let Some(window) = web_sys::window() else { return };
    let Ok(Some(parent)) = window.parent() else { return };
    let payload = js_sys::Object::new();
    let _ = js_sys::Reflect::set(&payload, &wasm_bindgen::JsValue::from_str("type"), &wasm_bindgen::JsValue::from_str("tahoe-deckcraft-present"));
    let _ = js_sys::Reflect::set(&payload, &wasm_bindgen::JsValue::from_str("active"), &wasm_bindgen::JsValue::from_bool(active));
    let _ = js_sys::Reflect::set(&payload, &"detachedSupported".into(), &true.into());
    let _ = parent.post_message(&payload.into(), "*");
}

async fn fetch_url_bytes(url: &str) -> Result<Vec<u8>, String> {
    let window = web_sys::window().ok_or_else(|| "Browser window unavailable.".to_string())?;
    let response = wasm_bindgen_futures::JsFuture::from(window.fetch_with_str(url))
        .await
        .map_err(|e| format!("Font download failed: {e:?}"))?;
    let response: web_sys::Response = response.dyn_into().map_err(|_| "Font response was invalid.".to_string())?;
    if !response.ok() {
        return Err(format!("HTTP {}", response.status()));
    }
    let buffer = response.array_buffer().map_err(|e| format!("Font buffer error: {e:?}"))?;
    let buffer = wasm_bindgen_futures::JsFuture::from(buffer).await.map_err(|e| format!("Font read failed: {e:?}"))?;
    let bytes = js_sys::Uint8Array::new(&buffer);
    let mut out = vec![0u8; bytes.length() as usize];
    bytes.copy_to(&mut out);
    Ok(out)
}

async fn fetch_url_text(url: &str) -> Result<String, String> {
    let window = web_sys::window().ok_or_else(|| "Browser window unavailable.".to_string())?;
    let response = wasm_bindgen_futures::JsFuture::from(window.fetch_with_str(url))
        .await
        .map_err(|e| format!("Download failed: {e:?}"))?;
    let response: web_sys::Response = response.dyn_into().map_err(|_| "Response was invalid.".to_string())?;
    if !response.ok() {
        return Err(format!("HTTP {}", response.status()));
    }
    let text = response.text().map_err(|e| format!("Text response error: {e:?}"))?;
    let text = wasm_bindgen_futures::JsFuture::from(text).await.map_err(|e| format!("Text read failed: {e:?}"))?;
    text.as_string().ok_or_else(|| "Response was not text.".to_string())
}

async fn load_tahoe_fonts() -> Option<std::sync::Arc<deckcraft_fonts::FontFace>> {
    let manifest = match fetch_url_text("../../assets/fonts/fonts.json").await {
        Ok(s) => s,
        Err(e) => { log::warn!("Khmer font manifest unavailable: {e}"); return None; }
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(&manifest) else {
        log::warn!("Invalid Tahoe fonts.json"); return None;
    };
    let Some(fonts) = value.get("fonts").and_then(serde_json::Value::as_array) else {
        return None;
    };
    let db = deckcraft_fonts::FontDb::global();
    // Restore the entire shipped Khmer OS collection in the Bundled Fonts
    // menu immediately. Font binaries still load on demand/in the background.
    // Windows-installed families never take precedence over these names.
    db.set_packaged_families(fonts.iter().filter_map(|font|{
        let file=font.get("file")?.as_str()?;
        if !file.starts_with("khmer-os/"){return None;}
        font.get("family")?.as_str().map(str::to_owned)
    }).collect());
    // Optional user-provided pack is only considered when actually installed.
    // Without this probe, 40 missing requests can stall WASM startup.
    // No pack-wide availability probe: each essential font is requested directly.
    let mut added = 0usize;
    for font in fonts {
        let Some(file) = font.get("file").and_then(serde_json::Value::as_str) else { continue };
        // Only preload font binaries shipped with this WASM build. Missing Khmer OS
        // files and remote sources previously caused dozens of serial network requests
        // and kept the editor behind its 20-second startup timeout.
        let essential = matches!(file,
            "khmer-os/KhmerOSbattambang.ttf"
            | "khmer-os/KhmerOSBattambang-Bold.ttf"
            | "SFHelloKOKH-Regular.woff");
        if !essential { continue; }
        let mut urls = Vec::new();
        // GitHub Actions generates TrueType siblings for original WOFF fonts.
        // WOFF containers are not accepted by DeckCraft's native font/shaping engine.
        if let Some(stem) = file.strip_suffix(".woff").or_else(|| file.strip_suffix(".woff2")) {
            urls.push(format!("fonts/{stem}.ttf"));
        } else if file.ends_with(".ttf") || file.ends_with(".otf") {
            if file.starts_with("khmer-os/") {
                urls.push(format!("../../assets/fonts/{file}"));
            } else {
                urls.push(format!("fonts/{file}"));
            }
        }
        // Fonts are loaded from compiled local TTF siblings only, never external URLs.
        let mut ok = false;
        for url in urls {
            // Only pass native sfnt files to FontDb. Fetch returns error for missing routes.
            if !url.to_ascii_lowercase().ends_with(".ttf") &&
               !url.to_ascii_lowercase().ends_with(".otf") &&
               !url.to_ascii_lowercase().ends_with(".ttc") {
                continue;
            }
            let Ok(bytes) = fetch_url_bytes(&url).await else { continue };
            let advertised = font.get("family").and_then(serde_json::Value::as_str).unwrap_or("");
            let n = db.add_packaged_font(advertised, bytes);
            if n > 0 {
                added += n;
                log::info!("DeckCraft Khmer font loaded: {file} ({url}), {n} face(s)");
                ok = true;
                break;
            }
            // An earlier manifest entry may already have registered this font.
            if db.has_family(font.get("family").and_then(serde_json::Value::as_str).unwrap_or("")) {
                ok = true;
                break;
            }
        }
        if !ok { log::warn!("No native TTF/OTF face was found for {file}"); }
    }
    let selected = db.fallback_for_filtered('ក', u32::MAX, |f| {
        f.covers('ខ') && !f.is_color() && f.data().len() < (20 << 20)
    });
    if let Some(ref face) = selected {
        log::info!("DeckCraft Khmer glyph fallback active: {} {} ({} new faces)", face.family, face.style, added);
    } else {
        log::warn!("No installed DeckCraft face covers Khmer characters! Check converted font assets.");
    }
    selected
}



async fn load_requested_tahoe_font(family:&str) {
    let db=deckcraft_fonts::FontDb::global();
    if db.has_family(family) {return;}
    let Ok(manifest)=fetch_url_text("../../assets/fonts/fonts.json").await else{return};
    let Ok(value)=serde_json::from_str::<serde_json::Value>(&manifest) else{return};
    let Some(fonts)=value.get("fonts").and_then(serde_json::Value::as_array) else{return};
    for font in fonts {
        let Some(name)=font.get("family").and_then(serde_json::Value::as_str) else{continue};
        if !name.eq_ignore_ascii_case(family){continue;}
        let Some(file)=font.get("file").and_then(serde_json::Value::as_str) else{continue};
        if !file.starts_with("khmer-os/")||file.contains("..")||
            !(file.ends_with(".ttf")||file.ends_with(".otf")){continue;}
        if let Ok(bytes)=fetch_url_bytes(&format!("../../assets/fonts/{file}")).await{
            let added=db.add_packaged_font(name, bytes);
            if added>0 || db.has_family(name) {
                log::info!("Restored bundled font on demand: {name} ({added} face(s))");
                DESKTOP_UI_FONT_REINSTALL.with(|p| *p.borrow_mut()=true);
                FONT_REPAINT_CONTEXT.with(|slot| {
                    if let Some(ctx)=slot.borrow().as_ref(){ctx.request_repaint();}
                });
            }
        }
    }
}

async fn load_remaining_tahoe_fonts() {
    let Ok(manifest) = fetch_url_text("../../assets/fonts/fonts.json").await else { return };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(&manifest) else { return };
    let Some(fonts) = value.get("fonts").and_then(serde_json::Value::as_array) else { return };
    let db = deckcraft_fonts::FontDb::global();
    let mut added = 0;
    for font in fonts {
        let Some(file) = font.get("file").and_then(serde_json::Value::as_str) else { continue };
        if !file.starts_with("khmer-os/") { continue; }
        if matches!(file,"khmer-os/KhmerOSbattambang.ttf" | "khmer-os/KhmerOSBattambang-Bold.ttf") { continue; }
        if !(file.ends_with(".ttf") || file.ends_with(".otf")) { continue; }
        let url = format!("../../assets/fonts/{file}");
        if let Ok(bytes) = fetch_url_bytes(&url).await {
            let advertised = font.get("family").and_then(serde_json::Value::as_str).unwrap_or("");
            added += db.add_packaged_font(advertised, bytes);
        }
    }
    if added>0 {
        DESKTOP_UI_FONT_REINSTALL.with(|p| *p.borrow_mut()=true);
        FONT_REPAINT_CONTEXT.with(|slot| {
            if let Some(ctx)=slot.borrow().as_ref(){ctx.request_repaint();}
        });
    }
    log::info!("PowerSlidePro: {} optional Khmer font faces loaded after startup", added);
}

fn smart_bible_groups(verses: &[BibleVerse]) -> Vec<Vec<BibleVerse>> {
    let mut out = Vec::new();
    let mut current: Vec<BibleVerse> = Vec::new();
    let mut chars = 0usize;
    for verse in verses {
        let n = verse.text.chars().count() + 8;
        let limit = if current.is_empty() { 310 } else { 260 };
        if !current.is_empty() && (current.len() >= 3 || chars + n > limit) {
            out.push(std::mem::take(&mut current));
            chars = 0;
        }
        current.push(verse.clone());
        chars += n;
        if n > 300 {
            out.push(std::mem::take(&mut current));
            chars = 0;
        }
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}

fn estimate_bible_font(group: &[BibleVerse], max_size: f32, min_size: f32) -> f32 {
    let chars: usize = group.iter().map(|v| v.text.chars().count() + 8).sum();
    let paragraphs = group.len().max(1) as f32;
    let mut size = max_size;
    // Conservative estimate for Khmer glyph widths in a centered 840×385 pt box.
    loop {
        let chars_per_line = (840.0 / (size * 0.58)).max(8.0);
        let lines = (chars as f32 / chars_per_line).ceil() + (paragraphs - 1.0) * 0.75;
        let needed = lines * size * 1.28;
        if needed <= 360.0 || size <= min_size {
            return size.max(min_size).min(max_size);
        }
        size -= 1.0;
    }
}

async fn fetch_bible_book_text(id: &str) -> Result<String, String> {
    let window = web_sys::window().ok_or_else(|| "Browser window unavailable.".to_string())?;
    let url = format!("../../data/books/{id}.json");
    let response = wasm_bindgen_futures::JsFuture::from(window.fetch_with_str(&url))
        .await
        .map_err(|e| format!("Bible download failed: {e:?}"))?;
    let response: web_sys::Response = response
        .dyn_into()
        .map_err(|_| "Bible response was invalid.".to_string())?;
    if !response.ok() {
        return Err(format!("Bible data {id} returned HTTP {}.", response.status()));
    }
    let text = response
        .text()
        .map_err(|e| format!("Bible response error: {e:?}"))?;
    let text = wasm_bindgen_futures::JsFuture::from(text)
        .await
        .map_err(|e| format!("Bible text read failed: {e:?}"))?;
    text.as_string().ok_or_else(|| "Bible response was not text.".to_string())
}

fn parse_bible_book(id: &str, raw: &str) -> Result<BibleBook, String> {
    let value: serde_json::Value = serde_json::from_str(raw).map_err(|e| format!("Bible data error: {e}"))?;
    let name = value.get("nameKm").and_then(serde_json::Value::as_str).unwrap_or(id).to_string();
    let chapter_count = value
        .get("chapterCount")
        .and_then(serde_json::Value::as_u64)
        .map(|n| n as usize)
        .unwrap_or(0);
    let chapters_obj = value.get("chapters").and_then(serde_json::Value::as_object).ok_or_else(|| "Bible book has no chapters.".to_string())?;
    let mut chapters = Vec::with_capacity(chapter_count.max(chapters_obj.len()));
    let count = chapter_count.max(chapters_obj.len());
    for chapter_no in 1..=count {
        let chapter = chapters_obj.get(&chapter_no.to_string());
        let verses_obj = chapter.and_then(|c| c.get("verses")).and_then(serde_json::Value::as_object);
        let mut verses = Vec::new();
        if let Some(map) = verses_obj {
            let mut numbered: Vec<(usize, String)> = map
                .iter()
                .filter_map(|(k, v)| Some((k.parse::<usize>().ok()?, v.as_str()?.to_string())))
                .collect();
            numbered.sort_by_key(|(n, _)| *n);
            verses.extend(numbered.into_iter().map(|(number, text)| BibleVerse { number, text }));
        }
        chapters.push(verses);
    }
    Ok(BibleBook { id: id.to_string(), name, chapters })
}

/// Web services: no file paths, so `pick_open`/`pick_save`/`read` stay `None` and the UI falls
/// back to `open_async` (browser picker → inbox) and `download`.
fn services(inbox: Inbox, ctx: egui::Context) -> Services {
    let open_inbox = inbox.clone();
    Services {
        open_async: Some(Box::new(move |purpose: &str, request: u64| {
            let inbox = open_inbox.clone();
            let ctx = ctx.clone();
            let dialog = match purpose {
                "picture" => rfd::AsyncFileDialog::new().add_filter("Pictures", PICTURE_EXTS),
                "audio" => rfd::AsyncFileDialog::new().add_filter("Audio", AUDIO_EXTS),
                "video" => rfd::AsyncFileDialog::new().add_filter("Video", VIDEO_EXTS),
                _ => rfd::AsyncFileDialog::new().add_filter("Presentations", PRESENTATION_EXTS),
            };
            wasm_bindgen_futures::spawn_local(async move {
                let Some(file) = dialog.pick_file().await else {
                    push_inbox(&inbox, InboxEvent::Cancelled { id: request });
                    ctx.request_repaint();
                    return;
                };
                let bytes = file.read().await;
                push_inbox(&inbox, InboxEvent::File(InboxFile { id: request, name: file.file_name(), bytes }));
                ctx.request_repaint();
            });
        })),
        write: Some(Box::new(|name: &str, bytes: &[u8]| download(name, bytes))),
        download: Some(Box::new(|name: &str, bytes: &[u8]| {
            if let Err(e) = download(name, bytes) {
                log::error!("download of {name} failed: {e}");
            }
        })),
        inbox: Some(inbox),
        ..Default::default()
    }
}

fn push_inbox(inbox: &Inbox, event: InboxEvent) {
    inbox.lock().unwrap_or_else(|e| e.into_inner()).push(event);
}

/// Trigger a browser download of `bytes` named after the last component of `path`.
fn download(path: &str, bytes: &[u8]) -> Result<(), String> {
    let js = |e: wasm_bindgen::JsValue| format!("{e:?}");
    let name = std::path::Path::new(path).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "deckcraft".into());
    let window = web_sys::window().ok_or("no window")?;
    let document = window.document().ok_or("no document")?;
    let parts = js_sys::Array::of1(&js_sys::Uint8Array::from(bytes));
    let opts = web_sys::BlobPropertyBag::new();
    opts.set_type(mime_for(&name));
    let blob = web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &opts).map_err(js)?;
    let url = web_sys::Url::create_object_url_with_blob(&blob).map_err(js)?;
    let a: web_sys::HtmlAnchorElement = document.create_element("a").map_err(js)?.dyn_into().map_err(|_| "not an anchor")?;
    a.set_href(&url);
    a.set_download(&name);
    a.style().set_property("display", "none").map_err(js)?;
    let body = document.body().ok_or("no body")?;
    body.append_child(&a).map_err(js)?;
    a.click();
    a.remove();
    // Revoke after the click has been dispatched; the download keeps its own reference.
    let revoke = wasm_bindgen::closure::Closure::once_into_js(move || {
        web_sys::Url::revoke_object_url(&url).ok();
    });
    window.set_timeout_with_callback_and_timeout_and_arguments_0(revoke.unchecked_ref(), 10_000).map_err(js)?;
    Ok(())
}

fn mime_for(name: &str) -> &'static str {
    match name.rsplit('.').next().map(str::to_ascii_lowercase).as_deref() {
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("pdf") => "application/pdf",
        Some("gif") => "image/gif",
        Some("txt") => "text/plain",
        Some("pptx") => "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        Some("deckcraft") => "application/zip",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod smart_bible_abbreviation_tests {
    use super::*;

    #[test]
    fn khmer_book_shorthand_resolves_to_original_bible_catalog() {
        for (input, id, chapter, first, last) in [
            ("1សាំយ៉ូ7:5-12", "1SA", 7, 5, 12),
            ("1សាំយ៉ូ7:3-6", "1SA", 7, 3, 6),
            ("1សាំយ៉ូ7:7-11", "1SA", 7, 7, 11),
            ("1សាំយ៉ូ7:12-17", "1SA", 7, 12, 17),
            ("1សាំយ៉ូអែល7:5-12", "1SA", 7, 5, 12),
            ("2សាំយ៉ូ7:5-12", "2SA", 7, 5, 12),
            ("2ពង្សាវតា23:25-26", "2KI", 23, 25, 26),
            ("1ពង្សាវតា7:5-12", "1KI", 7, 5, 12),
            ("ទំនុក48:14", "PSA", 48, 14, 14),
            ("ទំនុកតំកើង48:14", "PSA", 48, 14, 14),
            ("ទំនុកដំកើង៤៨៖១៤", "PSA", 48, 14, 14),
        ] {
            let r = parse_smart_bible_ref(input).unwrap_or_else(|| panic!("Cannot read: {input}"));
            assert_eq!((r.book_id.as_str(), r.chapter, r.verse_start, r.verse_end),
                       (id, chapter, first, last), "{input}");
        }
    }

    #[test]
    fn abbreviated_book_must_be_unambiguous_and_keep_number() {
        assert!(resolve_smart_book("ពង្សាវតា").is_none());
        assert!(resolve_smart_book("សាំយ៉ូ").is_none());
        assert!(resolve_smart_book("1ពង្សាវតា").is_some_and(|(id, _)| id == "1KI"));
        assert!(resolve_smart_book("2ពង្សាវតា").is_some_and(|(id, _)| id == "2KI"));
    }

    #[test]
    fn repair_expands_names_without_touching_service_headings() {
        let text = "ព្រះបន្ទូលម៉ោង9:30\n1សាំយ៉ូ7:5-12\n2ពង្សាវតា23:25-26\nទំនុក48:14";
        let fixed = expand_smart_refs(text);
        assert!(fixed.starts_with("ព្រះបន្ទូលម៉ោង9:30\n"));
        assert!(fixed.contains("1សាំយូអែល7:5-12"));
        assert!(fixed.contains("2ពង្សាវតារក្សត្រ23:25-26"));
        assert!(fixed.contains("ទំនុកដំកើង48:14"));
        assert_eq!(expand_smart_refs(&fixed), fixed);
    }

    #[test]
    fn smart_tokens_accept_abbreviations_in_program() {
        let tokens = parse_smart_tokens("ព្រះបន្ទូលម៉ោង9:30\n1សាំយ៉ូ7:5-12\nទំនុក48:14").unwrap();
        assert!(matches!(tokens.as_slice(), [SmartToken::Heading(_), SmartToken::Bible(_), SmartToken::Bible(_)]));
    }
}
