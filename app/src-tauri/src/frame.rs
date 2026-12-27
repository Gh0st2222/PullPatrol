//! The window comes back with the size and the place it had.

use patrol_core::ghost_core::config::write_atomic;
use patrol_core::ghost_core::util::home;
use serde::{Deserialize, Serialize};
use tauri::{PhysicalPosition, PhysicalSize, WebviewWindow, Window};

#[derive(Serialize, Deserialize, Clone, Copy)]
struct Frame {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    full: bool,
}

fn file() -> std::path::PathBuf {
    home().join("window.json")
}

pub fn keep(w: &Window) {
    let full = w.is_maximized().unwrap_or(false);
    let old: Option<Frame> = std::fs::read(file()).ok().and_then(|b| serde_json::from_slice(&b).ok());
    let (Ok(p), Ok(s)) = (w.outer_position(), w.inner_size()) else { return };
    // A maximized window keeps the size it had before, so that making it smaller again gives something useful.
    let f = match old {
        Some(o) if full => Frame { full, ..o },
        _ if w.is_minimized().unwrap_or(false) => return,
        _ => Frame { x: p.x, y: p.y, width: s.width, height: s.height, full },
    };
    let _ = serde_json::to_vec(&f).map(|v| write_atomic(&file(), &v));
}

/// `quiet` windows of the tests stay off the screen.
pub fn restore(w: &WebviewWindow, quiet: bool) {
    let Some(f) = std::fs::read(file()).ok().and_then(|b| serde_json::from_slice::<Frame>(&b).ok()) else { return };
    if f.width < 400 || f.height < 300 || f.width > 16_000 || f.height > 16_000 {
        return;
    }
    // The screen it was on may be gone, or smaller now. The title bar has to be within reach.
    let seen = w.available_monitors().unwrap_or_default().iter().any(|m| {
        let (p, s) = (m.position(), m.size());
        let (right, bottom) = (p.x + s.width as i32, p.y + s.height as i32);
        f.x + 120 < right && f.x + f.width as i32 - 120 > p.x && f.y >= p.y - 10 && f.y + 40 < bottom && f.width <= s.width + 40 && f.height <= s.height + 40
    });
    if !quiet && !seen {
        return;
    }
    let _ = w.set_size(PhysicalSize::new(f.width, f.height));
    if !quiet {
        let _ = w.set_position(PhysicalPosition::new(f.x, f.y));
        if f.full {
            let _ = w.maximize();
        }
    }
}
