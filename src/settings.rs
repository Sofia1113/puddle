use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

fn default_hotkey() -> String {
    "shift+cmd+v".to_string()
}

fn default_main_window_hotkey() -> String {
    "shift+cmd+m".to_string()
}

fn default_max_items() -> u64 {
    1000
}

fn default_true() -> bool {
    true
}

fn default_window_position() -> String {
    "cursor".to_string()
}

fn default_appearance_mode() -> String {
    "light".to_string()
}

fn default_accent_theme() -> String {
    "glacier_blue".to_string()
}

fn default_picker_size() -> String {
    "standard".to_string()
}

fn default_ignored_apps() -> Vec<String> {
    vec![
        "com.1password.1password".to_string(),
        "com.bitwarden.desktop".to_string(),
    ]
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default = "default_hotkey")]
    pub hotkey: String,
    #[serde(default = "default_main_window_hotkey")]
    pub main_window_hotkey: String,
    #[serde(default = "default_max_items")]
    pub max_items: u64,
    #[serde(default)]
    pub launch_at_login: bool,
    #[serde(default = "default_true")]
    pub show_status_bar: bool,
    #[serde(default = "default_true")]
    pub show_dock_icon: bool,
    #[serde(default = "default_window_position")]
    pub window_position: String,
    #[serde(default = "default_appearance_mode")]
    pub appearance_mode: String,
    #[serde(default = "default_accent_theme")]
    pub accent_theme: String,
    #[serde(default = "default_picker_size")]
    pub picker_size: String,
    #[serde(default = "default_true")]
    pub space_preview_enabled: bool,
    #[serde(default)]
    pub plain_text_mode: bool,
    #[serde(default)]
    pub paused: bool,
    #[serde(default = "default_ignored_apps")]
    pub ignored_apps: Vec<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            hotkey: default_hotkey(),
            main_window_hotkey: default_main_window_hotkey(),
            max_items: default_max_items(),
            launch_at_login: false,
            show_status_bar: true,
            show_dock_icon: true,
            window_position: default_window_position(),
            appearance_mode: default_appearance_mode(),
            accent_theme: default_accent_theme(),
            picker_size: default_picker_size(),
            space_preview_enabled: true,
            plain_text_mode: false,
            paused: false,
            ignored_apps: default_ignored_apps(),
        }
    }
}

impl Settings {
    pub fn picker_width(&self) -> f32 {
        if self.picker_size == "compact" {
            320.0
        } else {
            360.0
        }
    }

    pub fn load(path: &Path) -> Self {
        match std::fs::read(path) {
            Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_else(|e| {
                eprintln!("settings parse failed, using defaults: {e}");
                Self::default()
            }),
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let text = serde_json::to_string_pretty(self).unwrap_or_else(|_| "{}".to_string());
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, text)?;
        std::fs::rename(&tmp, path)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mods {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub cmd: bool,
}

pub fn combo_from_parts(mods: Mods, key: &str) -> String {
    let mut parts: Vec<String> = Vec::new();
    if mods.ctrl {
        parts.push("ctrl".to_string());
    }
    if mods.alt {
        parts.push("alt".to_string());
    }
    if mods.shift {
        parts.push("shift".to_string());
    }
    if mods.cmd {
        parts.push("cmd".to_string());
    }
    parts.push(key.to_ascii_lowercase());
    parts.join("+")
}

pub fn parse_combo(combo: &str) -> Option<(Mods, String)> {
    let mut mods = Mods::default();
    let mut key: Option<String> = None;
    for raw in combo.split('+') {
        let part = raw.trim().to_ascii_lowercase();
        match part.as_str() {
            "ctrl" | "control" => mods.ctrl = true,
            "alt" | "option" | "opt" => mods.alt = true,
            "shift" => mods.shift = true,
            "cmd" | "command" | "super" | "meta" => mods.cmd = true,
            "" => return None,
            _ => {
                if key.is_some() {
                    return None;
                }
                key = Some(part);
            }
        }
    }
    key.map(|k| (mods, k))
}

pub fn pretty_combo(combo: &str) -> String {
    let Some((mods, key)) = parse_combo(combo) else {
        return combo.to_string();
    };
    let mut out = String::new();
    if mods.ctrl {
        out.push('⌃');
    }
    if mods.alt {
        out.push('⌥');
    }
    if mods.shift {
        out.push('⇧');
    }
    if mods.cmd {
        out.push('⌘');
    }
    out.push_str(&key.to_ascii_uppercase());
    out
}

pub fn is_modifier_only_key(key: &str) -> bool {
    matches!(
        key.to_ascii_lowercase().as_str(),
        "cmd" | "command" | "ctrl" | "control" | "alt" | "option" | "shift" | "fn" | "function"
    )
}

pub const LOGIN_AGENT_LABEL: &str = "com.puddle.clipboard.login";

pub fn login_agent_path(home: &Path) -> PathBuf {
    home.join("Library/LaunchAgents")
        .join(format!("{LOGIN_AGENT_LABEL}.plist"))
}

pub fn login_agent_plist(exe: &Path) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>{LOGIN_AGENT_LABEL}</string>
    <key>ProgramArguments</key>
    <array>
        <string>{}</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>ProcessType</key>
    <string>Interactive</string>
</dict>
</plist>
"#,
        exe.to_string_lossy()
    )
}

pub fn write_login_plist(path: &Path, exe: &Path) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, login_agent_plist(exe))
}

pub fn apply_login_item(enabled: bool, exe: &Path, home: &Path) -> Result<(), String> {
    let path = login_agent_path(home);
    let uid = current_uid();
    let domain = format!("gui/{uid}");
    let plist_path = path.to_string_lossy().into_owned();
    if enabled {
        write_login_plist(&path, exe).map_err(|e| format!("写入自启配置失败: {e}"))?;
        let bootstrap = |domain: &str, plist_path: &str| {
            std::process::Command::new("/bin/launchctl")
                .args(["bootstrap", domain, plist_path])
                .status()
        };
        let status = bootstrap(&domain, &plist_path);
        let ok = matches!(&status, Ok(s) if s.success());
        if !ok {
            let _ = std::process::Command::new("/bin/launchctl")
                .args(["bootout", &domain, &plist_path])
                .status();
            let retry = bootstrap(&domain, &plist_path);
            if !matches!(&retry, Ok(s) if s.success()) {
                let _ = std::fs::remove_file(&path);
                return Err("launchctl bootstrap 注册自启失败".to_string());
            }
        }
    } else {
        let _ = std::process::Command::new("/bin/launchctl")
            .args(["bootout", &domain, &plist_path])
            .status();
        if path.exists() {
            std::fs::remove_file(&path).map_err(|e| format!("删除自启配置失败: {e}"))?;
        }
    }
    Ok(())
}

fn current_uid() -> String {
    if let Ok(out) = std::process::Command::new("id").arg("-u").output() {
        if let Ok(text) = String::from_utf8(out.stdout) {
            let trimmed = text.trim();
            if !trimmed.is_empty() {
                return trimmed.to_string();
            }
        }
    }
    std::env::var("UID").unwrap_or_else(|_| "0".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combo_roundtrip_and_pretty() {
        let combo = combo_from_parts(
            Mods {
                ctrl: false,
                alt: false,
                shift: true,
                cmd: true,
            },
            "v",
        );
        assert_eq!(combo, "shift+cmd+v");
        let (mods, key) = parse_combo(&combo).unwrap();
        assert!(mods.shift && mods.cmd && !mods.ctrl && !mods.alt);
        assert_eq!(key, "v");
        assert_eq!(pretty_combo(&combo), "⇧⌘V");
        assert_eq!(pretty_combo("ctrl+alt+shift+cmd+k"), "⌃⌥⇧⌘K");
    }

    #[test]
    fn parse_combo_rejects_garbage() {
        assert!(parse_combo("").is_none());
        assert!(
            parse_combo("cmd+shift").is_none(),
            "modifier-only combo has no key"
        );
        assert!(parse_combo("cmd+v+x").is_none());
        assert!(parse_combo("cmd++v").is_none());
    }

    #[test]
    fn settings_save_load_roundtrip_and_legacy_compat() {
        let dir = std::env::temp_dir().join(format!("puddle-settings-test-{}", std::process::id()));
        let path = dir.join("settings.json");
        let mut s = Settings::default();
        s.max_items = 250;
        s.appearance_mode = "dark".to_string();
        s.accent_theme = "aurora_violet".to_string();
        s.picker_size = "compact".to_string();
        s.ignored_apps.push("com.example.app".to_string());
        s.save(&path).unwrap();
        let loaded = Settings::load(&path);
        assert_eq!(loaded.max_items, 250);
        assert_eq!(loaded.appearance_mode, "dark");
        assert_eq!(loaded.accent_theme, "aurora_violet");
        assert_eq!(loaded.picker_width(), 320.0);
        assert!(loaded.ignored_apps.iter().any(|a| a == "com.example.app"));

        let legacy = r#"{"hotkey":"shift+cmd+v","max_items":500,"launch_at_login":false,"show_status_bar":true,"show_dock_icon":true,"window_position":"center","ignored_apps":[]}"#;
        std::fs::write(&path, legacy).unwrap();
        let migrated = Settings::load(&path);
        assert_eq!(migrated.max_items, 500);
        assert_eq!(migrated.appearance_mode, "light");
        assert_eq!(migrated.accent_theme, "glacier_blue");
        assert!(migrated.space_preview_enabled);
    }

    #[test]
    fn login_plist_contains_exe_and_label() {
        let plist = login_agent_plist(Path::new("/Applications/Puddle.app/Contents/MacOS/Puddle"));
        assert!(plist.contains("com.puddle.clipboard.login"));
        assert!(plist.contains("/Applications/Puddle.app/Contents/MacOS/Puddle"));
        assert!(plist.contains("<true/>"));
    }

    #[test]
    fn modifier_only_keys_detected() {
        assert!(is_modifier_only_key("cmd"));
        assert!(is_modifier_only_key("Shift"));
        assert!(!is_modifier_only_key("v"));
    }
}
