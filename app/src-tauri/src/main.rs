#![windows_subsystem = "windows"]

mod commands;
mod files;

use patrol_core::ghost_core::engine::Kind;
use patrol_core::review::State;
use patrol_core::work::Stage;
use patrol_core::{News, Patrol};
use std::sync::Arc;
use tauri::{Emitter, Manager, UserAttentionType, WindowEvent};

pub struct App {
    pub patrol: Arc<Patrol>,
}

fn main() {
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
            let patrol = tauri::async_runtime::block_on(async {
                Patrol::new(Arc::new(move |n: News| {
                    let _ = h.emit("news", &n);
                    let done = match &n {
                        News::Review { review } => review.work.is_empty() && matches!(review.state, State::Done | State::Failed),
                        News::Work { work } => matches!(work.stage, Stage::Ready | Stage::Failed | Stage::Nothing),
                        News::Agent { event } => matches!(event.kind, Kind::Ask { .. }),
                        _ => false,
                    };
                    // The button in the taskbar lights up when there is something to look at.
                    if let Some(w) = h.get_webview_window("main").filter(|w| done && !quiet && !w.is_focused().unwrap_or(true)) {
                        let _ = w.request_user_attention(Some(UserAttentionType::Informational));
                    }
                }))
            });
            app.manage(App { patrol });
            std::thread::spawn(patrol_core::media::tidy);
            Ok(())
        })
        .on_window_event(|w, e| {
            if let WindowEvent::CloseRequested { api, .. } = e {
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
            tauri::async_runtime::block_on(patrol.engine.shutdown());
        }
    });
}
