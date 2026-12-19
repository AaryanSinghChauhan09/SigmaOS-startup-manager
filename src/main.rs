// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
use startup_manager::*;
use std::path::PathBuf;

fn main() {
    let home = std::env::var("HOME").unwrap_or_default();
    let dirs = vec![
        PathBuf::from("/etc/xdg/autostart"),
        PathBuf::from("/usr/share/autostart"),
        PathBuf::from(format!("{home}/.config/autostart")),
    ];
    let m = load(&dirs);
    let desktop = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_else(|_| "unknown".into());
    let act = active(&m, &desktop);
    println!(
        "desktop={desktop} autostart entries={} active={}",
        m.len(),
        act.len()
    );
    let mut hidden = 0;
    let mut disabled = 0;
    for e in m.values() {
        if e.hidden {
            hidden += 1;
        }
        if e.enabled_key == Some(false) {
            disabled += 1;
        }
    }
    println!(
        "hidden={hidden} explicitly-disabled={disabled} user-overrides={}",
        m.values().filter(|e| e.user_override).count()
    );
    for e in act.iter().take(15) {
        println!("  {} :: {}", e.id, e.exec);
    }
}
