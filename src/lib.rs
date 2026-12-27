// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
//! SigmaOS-startup-manager — XDG autostart inventory and audit.
//!
//! Parses .desktop files from /etc/xdg/autostart and
//! ~/.config/autostart; user entries override system ones by name.
//! Reports enabled/disabled state, OnlyShowIn/NotShowIn fit, and
//! hidden (NoDisplay) entries.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq)]
pub struct AutostartEntry {
    pub id: String, // file stem
    pub name: String,
    pub exec: String,
    pub source: PathBuf,           // which dir it came from
    pub user_override: bool,       // present in user dir
    pub hidden: bool,              // Hidden=true
    pub enabled_key: Option<bool>, // X-GNOME-Autostart-enabled
    pub delay: Option<u32>,        // X-GNOME-Autostart-Delay
    pub only_show_in: Vec<String>,
    pub not_show_in: Vec<String>,
    pub no_display: bool,
    pub try_exec: String,
}

fn parse_desktop(path: &Path) -> Option<AutostartEntry> {
    let text = std::fs::read_to_string(path).ok()?;
    let mut e = AutostartEntry {
        id: path.file_stem()?.to_string_lossy().to_string(),
        name: String::new(),
        exec: String::new(),
        source: path.to_path_buf(),
        user_override: false,
        hidden: false,
        enabled_key: None,
        delay: None,
        only_show_in: vec![],
        not_show_in: vec![],
        no_display: false,
        try_exec: String::new(),
    };
    for raw in text.lines() {
        let l = raw.trim();
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        let Some((k, v)) = l.split_once('=') else {
            continue;
        };
        match k.trim() {
            "Name" => e.name = v.trim().to_string(),
            "Exec" => e.exec = v.trim().to_string(),
            "TryExec" => e.try_exec = v.trim().to_string(),
            "Hidden" => e.hidden = v.trim() == "true",
            "NoDisplay" => e.no_display = v.trim() == "true",
            "X-GNOME-Autostart-enabled" => e.enabled_key = Some(v.trim() == "true"),
            "X-GNOME-Autostart-Delay" => e.delay = v.trim().parse().ok(),
            "OnlyShowIn" => {
                e.only_show_in = v
                    .split(';')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect()
            }
            "NotShowIn" => {
                e.not_show_in = v
                    .split(';')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect()
            }
            _ => {}
        }
    }
    if e.name.is_empty() {
        e.name = e.id.clone();
    }
    Some(e)
}

/// Load merged autostart set: user dir overrides system dir by id.
pub fn load(dirs: &[PathBuf]) -> BTreeMap<String, AutostartEntry> {
    let mut map: BTreeMap<String, AutostartEntry> = BTreeMap::new();
    // system dirs first, user dirs later (later overrides)
    for d in dirs {
        let is_user = d.to_string_lossy().contains(".config");
        let Ok(rd) = std::fs::read_dir(d) else {
            continue;
        };
        for ent in rd.flatten() {
            let p = ent.path();
            if p.extension().and_then(|x| x.to_str()) != Some("desktop") {
                continue;
            }
            if let Some(mut e) = parse_desktop(&p) {
                e.user_override = is_user;
                map.insert(e.id.clone(), e);
            }
        }
    }
    map
}

/// Would this entry run in the given desktop session?
pub fn applies_to(e: &AutostartEntry, desktop: &str) -> bool {
    if e.hidden || e.enabled_key == Some(false) {
        return false;
    }
    if !e.only_show_in.is_empty()
        && !e
            .only_show_in
            .iter()
            .any(|d| d.eq_ignore_ascii_case(desktop))
    {
        return false;
    }
    !e.not_show_in
        .iter()
        .any(|d| d.eq_ignore_ascii_case(desktop))
}

/// Entries that will actually start in this session.
pub fn active<'a>(
    map: &'a BTreeMap<String, AutostartEntry>,
    desktop: &str,
) -> Vec<&'a AutostartEntry> {
    map.values().filter(|e| applies_to(e, desktop)).collect()
}

pub mod boot_manager;
pub mod startup;

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn parses_keys() {
        let dir = std::env::temp_dir().join("sa-test");
        fs::create_dir_all(&dir).unwrap();
        let f = dir.join("foo.desktop");
        fs::write(&f, "[Desktop Entry]\nType=Application\nName=Foo\nExec=foo --x\nX-GNOME-Autostart-enabled=false\nOnlyShowIn=GNOME;KDE;\n").unwrap();
        let e = parse_desktop(&f).unwrap();
        assert_eq!(e.name, "Foo");
        assert_eq!(e.exec, "foo --x");
        assert_eq!(e.enabled_key, Some(false));
        assert_eq!(e.only_show_in, vec!["GNOME", "KDE"]);
        assert!(!applies_to(&e, "GNOME")); // disabled
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn user_overrides_system() {
        let sys = std::env::temp_dir().join("sa-sys");
        let usr = std::env::temp_dir().join("sa-usr/.config/autostart");
        fs::create_dir_all(&sys).unwrap();
        fs::create_dir_all(&usr).unwrap();
        fs::write(sys.join("a.desktop"), "Name=SysA\nExec=sys\n").unwrap();
        fs::write(usr.join("a.desktop"), "Name=UsrA\nExec=usr\nHidden=true\n").unwrap();
        let dirs = vec![sys.clone(), usr.clone()];
        let m = load(&dirs);
        assert_eq!(m["a"].name, "UsrA");
        assert!(m["a"].hidden);
        fs::remove_dir_all(sys.parent().unwrap().join("sa-sys")).ok();
        fs::remove_dir_all(std::env::temp_dir().join("sa-usr")).ok();
    }
}
