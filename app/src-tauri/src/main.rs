#![windows_subsystem = "windows"]

mod commands;
mod files;
mod frame;
mod notice;

use patrol_core::{News, Patrol};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tauri::{Emitter, Manager, WindowEvent};

pub struct App {
    pub patrol: Arc<Patrol>,
    /// The installer of a newer version, downloaded and checked.
    pub installer: Mutex<Option<PathBuf>>,
}

/// Asks Windows. The usual check in Rust is always true in a program that was built for AVX2.
fn has_avx2() -> bool {
    #[cfg(windows)]
    return unsafe { windows::Win32::System::Threading::IsProcessorFeaturePresent(windows::Win32::System::Threading::PROCESSOR_FEATURE_ID(40)).as_bool() };
    #[cfg(not(windows))]
    true
}

/// Somebody has moved the program to another computer. The installer brings the right version.
fn wrong_processor() {
    #[cfg(windows)]
    unsafe {
        use windows::core::w;
        use windows::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONINFORMATION, MB_OK};
        MessageBoxW(None, w!("This version of PullPatrol is for processors with AVX2, and this computer has none. Please run the PullPatrol installer here. It picks the version that fits."), w!("PullPatrol"), MB_OK | MB_ICONINFORMATION);
    }
}

fn main() {
    // The uninstaller asks for this when the user wants nothing to stay.
    if std::env::args().any(|a| a == "--forget") {
        return patrol_core::forget();
    }
    if cfg!(target_feature = "avx2") && !has_avx2() {
        return wrong_processor();
    }
    run();
}

/// On its own, so that nothing made for AVX2 runs before the check.
#[inline(never)]
fn run() {
    let mut builder = tauri::Builder::default();
    let mut context = tauri::generate_context!();
    let quiet = std::env::var("PULLPATROL_QUIET").is_ok();
    if quiet {
        // The tests run while someone uses the computer: off the screen, and never in front.
        // This has to be known before the window exists, because a new one takes the focus.
        for w in &mut context.config_mut().app.windows {
            (w.focus, w.focusable, w.skip_taskbar, w.center) = (false, false, true, false);
            (w.x, w.y) = (Some(-9000.0), Some(100.0));
        }
    } else {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.unminimize();
                let _ = w.show();
                let _ = w.set_focus();
            }
        }));
    }
    let app = builder
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .register_asynchronous_uri_scheme_protocol("pp", |ctx, request, respond| {
            let app = ctx.app_handle().clone();
            tauri::async_runtime::spawn(async move { respond.respond(files::answer(&app, request).await) });
        })
        .setup(move |app| {
            let h = app.handle().clone();
            let told = notice::Told::default();
            let patrol = tauri::async_runtime::block_on(async {
                Patrol::new(Arc::new(move |n: News| {
                    let _ = h.emit("news", &n);
                    if let Some(x) = told.worth(&n) {
                        notice::show(&h, x);
                    }
                }))
            });
            app.manage(App { patrol: patrol.clone(), installer: Default::default() });
            tauri::async_runtime::spawn(patrol.clone().keep_watch());
            tauri::async_runtime::spawn(patrol.clone().keep_team());
            tauri::async_runtime::spawn(patrol.keep_fresh());
            if let Some(w) = app.get_webview_window("main") {
                frame::restore(&w, quiet);
            }
            Ok(())
        })
        .on_window_event(|w, e| {
            if let WindowEvent::CloseRequested { api, .. } = e {
                if let Some(w) = w.get_webview_window(w.label()) {
                    frame::keep(&w);
                }
                let n = w.state::<App>().patrol.running();
                if n > 0 {
                    api.prevent_close();
                    let _ = w.emit("closing", n);
                }
            }
        })
        .invoke_handler(commands::all())
        .build(context)
        .expect("PullPatrol couldn't start");
    app.run(|app, e| {
        if let tauri::RunEvent::Exit = e {
            let patrol = &app.state::<App>().patrol;
            patrol.stop_all();
            // The others needn't wait for what stops here. Without a connection the window closes all the same.
            tauri::async_runtime::block_on(async { let _ = tokio::time::timeout(std::time::Duration::from_secs(4), patrol.leave()).await; });
            tauri::async_runtime::block_on(patrol.engine.shutdown());
        }
    });
}
