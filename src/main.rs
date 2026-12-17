// DraveContrast 1.0 - kleurcontrast-checker volgens WCAG (Dravenlock, Roger & Claudio).
// Rust + WebView2. Het scherm staat in src/contrast.html; dit bestand doet instellingen,
// CSS opslaan en de pipet (een kleur van het scherm pakken).
#![windows_subsystem = "windows"]

use std::borrow::Cow;
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use base64::Engine;
use rfd::FileDialog;
use serde_json::{json, Map, Value};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::platform::windows::IconExtWindows;
use tao::window::{Icon, WindowBuilder};
use wry::{WebContext, WebView, WebViewBuilder};

const APP: &str = "DraveContrast";
const VERSIE: &str = env!("CARGO_PKG_VERSION");
const PAGINA: &str = include_str!("contrast.html");
const LOGO: &[u8] = include_bytes!("../assets/icon128.png");

fn app_map() -> PathBuf {
    std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())).unwrap_or_else(|| PathBuf::from("."))
}
fn cfg_pad() -> PathBuf {
    app_map().join("dravecontrast_config.json")
}
fn log_fout(s: &str) {
    let p = app_map().join("cache");
    let _ = std::fs::create_dir_all(&p);
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(p.join("error.log")) {
        let _ = writeln!(f, "{}", s);
    }
}
fn lees_cfg() -> Map<String, Value> {
    std::fs::read_to_string(cfg_pad()).ok()
        .and_then(|s| serde_json::from_str::<Value>(s.trim_start_matches('\u{feff}')).ok())
        .and_then(|v| v.as_object().cloned()).unwrap_or_default()
}
fn bewaar_cfg(c: &Map<String, Value>) {
    if let Ok(s) = serde_json::to_string_pretty(&Value::Object(c.clone())) {
        let _ = std::fs::write(cfg_pad(), s);
    }
}
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}
#[repr(C)]
struct Punt {
    x: i32,
    y: i32,
}
#[link(name = "shell32")]
extern "system" {
    fn ShellExecuteW(h: isize, op: *const u16, file: *const u16, params: *const u16, dir: *const u16, show: i32) -> isize;
}
#[link(name = "user32")]
extern "system" {
    fn GetCursorPos(p: *mut Punt) -> i32;
    fn GetAsyncKeyState(k: i32) -> i16;
    fn GetDC(h: isize) -> isize;
    fn ReleaseDC(h: isize, dc: isize) -> i32;
}
#[link(name = "gdi32")]
extern "system" {
    fn GetPixel(dc: isize, x: i32, y: i32) -> u32;
}
#[link(name = "kernel32")]
extern "system" {
    fn GetUserDefaultLocaleName(buf: *mut u16, len: i32) -> i32;
}
fn open_extern(url: &str) {
    if url.starts_with("https://") || url.starts_with("mailto:") {
        let (op, f) = (wide("open"), wide(url));
        unsafe { ShellExecuteW(0, op.as_ptr(), f.as_ptr(), std::ptr::null(), std::ptr::null(), 1) };
    }
}
fn systeem_nl() -> bool {
    let mut buf = [0u16; 85];
    let n = unsafe { GetUserDefaultLocaleName(buf.as_mut_ptr(), 85) };
    n > 1 && String::from_utf16_lossy(&buf[..(n as usize - 1)]).to_lowercase().starts_with("nl")
}
fn js(wv: &WebView, code: &str) {
    if let Err(e) = wv.evaluate_script(code) {
        log_fout(&format!("js: {e}"));
    }
}

enum Ev {
    Ipc(String),
    Js(String),
}

/// Pipet: volg de muis en geef de kleur eronder door. Spatie of Enter = pakken, Esc = stoppen.
fn start_pipet(proxy: EventLoopProxy<Ev>, bezig: Arc<AtomicBool>, doel: String) {
    if bezig.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(move || {
        let toets = |k: i32| unsafe { GetAsyncKeyState(k) } as u16 & 0x8000 != 0;
        // wacht tot de toetsen los zijn (de klik/toets waarmee de pipet startte)
        let begin = std::time::Instant::now();
        while (toets(0x20) || toets(0x0D)) && begin.elapsed().as_secs() < 3 {
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let mut laatste = String::new();
        let einde = std::time::Instant::now() + std::time::Duration::from_secs(90);
        loop {
            let mut p = Punt { x: 0, y: 0 };
            let kleur = unsafe {
                GetCursorPos(&mut p);
                let dc = GetDC(0);
                let c = GetPixel(dc, p.x, p.y);
                ReleaseDC(0, dc);
                c
            };
            let hex = if kleur == 0xFFFF_FFFF { String::new() } else { format!("#{:02x}{:02x}{:02x}", kleur & 0xFF, (kleur >> 8) & 0xFF, (kleur >> 16) & 0xFF) };
            if !hex.is_empty() && hex != laatste {
                laatste = hex.clone();
                let _ = proxy.send_event(Ev::Js(format!("DC.pipet({},{},false)", Value::String(doel.clone()), Value::String(hex))));
            }
            if toets(0x20) || toets(0x0D) {
                let _ = proxy.send_event(Ev::Js(format!("DC.pipet({},{},true)", Value::String(doel.clone()), Value::String(laatste.clone()))));
                break;
            }
            if toets(0x1B) || std::time::Instant::now() > einde {
                let _ = proxy.send_event(Ev::Js("DC.pipetStop()".into()));
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(30));
        }
        bezig.store(false, Ordering::SeqCst);
    });
}

fn main() {
    std::panic::set_hook(Box::new(|info| log_fout(&format!("paniek: {info}"))));
    let mut cfg = lees_cfg();
    let zoom = cfg.get("zoom").and_then(|v| v.as_f64()).unwrap_or(1.0).clamp(0.8, 2.2);
    let mut init = cfg.clone();
    init.insert("version".into(), json!(VERSIE));
    init.insert("sysnl".into(), json!(systeem_nl()));
    init.insert("logo".into(), json!(format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(LOGO))));
    let init = format!("window.__dcCfg = {};", Value::Object(init));

    let ev = EventLoopBuilder::<Ev>::with_user_event().build();
    let proxy = ev.create_proxy();
    let pproxy = ev.create_proxy();
    let mut wb = WindowBuilder::new().with_title(APP).with_inner_size(tao::dpi::LogicalSize::new(1180.0, 860.0))
        .with_min_inner_size(tao::dpi::LogicalSize::new(560.0, 520.0));
    if let Ok(icon) = Icon::from_resource(1, None) {
        wb = wb.with_window_icon(Some(icon));
    }
    let win = match wb.build(&ev) {
        Ok(w) => w,
        Err(e) => {
            log_fout(&format!("venster: {e}"));
            return;
        }
    };
    let data = app_map().join("cache").join("webview");
    let _ = std::fs::create_dir_all(&data);
    let mut ctx = WebContext::new(Some(data));
    let wv = match WebViewBuilder::new_with_web_context(&mut ctx)
        .with_initialization_script(&init)
        .with_custom_protocol("dravecontrast".into(), |_id, req| {
            if req.uri().path() == "/" {
                wry::http::Response::builder().header("Content-Type", "text/html; charset=utf-8").body(Cow::Borrowed(PAGINA.as_bytes())).unwrap()
            } else {
                wry::http::Response::builder().status(404).body(Cow::Borrowed(&b""[..])).unwrap()
            }
        })
        .with_url("http://dravecontrast.localhost/")
        .with_ipc_handler(move |req| {
            let _ = proxy.send_event(Ev::Ipc(req.body().clone()));
        })
        .with_navigation_handler(|url| url.starts_with("http://dravecontrast.localhost") || url.starts_with("about:"))
        .with_devtools(false)
        .build(&win)
    {
        Ok(w) => w,
        Err(e) => {
            log_fout(&format!("webview: {e}"));
            return;
        }
    };
    let _ = wv.zoom(zoom);
    let bezig = Arc::new(AtomicBool::new(false));
    ev.run(move |event, _, cf| {
        *cf = ControlFlow::Wait;
        let _ = &ctx;
        match event {
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => *cf = ControlFlow::Exit,
            Event::UserEvent(Ev::Js(code)) => {
                js(&wv, &code);
                if code.ends_with(",true)") {
                    win.set_focus();
                }
            }
            Event::UserEvent(Ev::Ipc(s)) => {
                let v: Value = match serde_json::from_str(&s) {
                    Ok(v) => v,
                    Err(_) => return,
                };
                match v.get("cmd").and_then(|x| x.as_str()).unwrap_or("") {
                    "cfg" => {
                        if let Some(k) = v.get("key").and_then(|x| x.as_str()) {
                            cfg.insert(k.to_string(), v.get("value").cloned().unwrap_or(Value::Null));
                            bewaar_cfg(&cfg);
                        }
                    }
                    "zoom" => {
                        let f = v.get("f").and_then(|x| x.as_f64()).unwrap_or(1.0).clamp(0.8, 2.2);
                        let _ = wv.zoom(f);
                        cfg.insert("zoom".into(), json!(f));
                        bewaar_cfg(&cfg);
                    }
                    "pipet" => {
                        let doel = v.get("doel").and_then(|x| x.as_str()).unwrap_or("fg").to_string();
                        start_pipet(pproxy.clone(), bezig.clone(), doel);
                    }
                    "save_css" => {
                        let tekst = v.get("text").and_then(|x| x.as_str()).unwrap_or("").to_string();
                        let nl = v.get("nl").and_then(|x| x.as_bool()).unwrap_or(true);
                        if let Some(mut p) = FileDialog::new().set_parent(&win).set_title(if nl { "CSS opslaan" } else { "Save CSS" })
                            .add_filter("CSS", &["css"]).set_file_name("kleuren.css").save_file()
                        {
                            if !p.extension().map(|e| e.to_string_lossy().eq_ignore_ascii_case("css")).unwrap_or(false) {
                                p = PathBuf::from(format!("{}.css", p.to_string_lossy()));
                            }
                            let ok = std::fs::write(&p, tekst.replace("\r\n", "\n").replace('\n', "\r\n")).is_ok();
                            js(&wv, &format!("DC.toast({})", Value::String(if ok { if nl { "CSS opgeslagen." } else { "CSS saved." } } else if nl { "Opslaan is niet gelukt." } else { "Saving failed." }.into())));
                        }
                    }
                    "open_url" => open_extern(v.get("url").and_then(|x| x.as_str()).unwrap_or("")),
                    _ => {}
                }
            }
            _ => {}
        }
    });
}
