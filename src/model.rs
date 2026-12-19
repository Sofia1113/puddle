use sha2::{Digest, Sha256};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClipKind {
    Text,
    Image,
    Files,
}

impl ClipKind {
    pub fn as_str(self) -> &'static str {
        match self {
            ClipKind::Text => "text",
            ClipKind::Image => "image",
            ClipKind::Files => "files",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "image" => ClipKind::Image,
            "files" => ClipKind::Files,
            _ => ClipKind::Text,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContentCategory {
    All,
    Pinned,
    Frequent,
    Text,
    Image,
    Code,
    Link,
    Color,
    Files,
}

impl ContentCategory {
    pub const PICKER_CYCLE: [ContentCategory; 8] = [
        Self::All,
        Self::Pinned,
        Self::Text,
        Self::Code,
        Self::Link,
        Self::Color,
        Self::Image,
        Self::Files,
    ];

    pub const SIDEBAR_PRIMARY: [ContentCategory; 3] = [Self::All, Self::Pinned, Self::Frequent];

    pub const SIDEBAR_TYPES: [ContentCategory; 6] = [
        Self::Text,
        Self::Image,
        Self::Code,
        Self::Link,
        Self::Color,
        Self::Files,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::All => "全部记录",
            Self::Pinned => "置顶",
            Self::Frequent => "常用片段",
            Self::Text => "文本",
            Self::Image => "图片",
            Self::Code => "代码",
            Self::Link => "链接",
            Self::Color => "颜色",
            Self::Files => "文件",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::All => "全部",
            _ => self.label(),
        }
    }

    pub fn next_in_picker(self) -> Self {
        let idx = Self::PICKER_CYCLE
            .iter()
            .position(|c| *c == self)
            .unwrap_or(0);
        Self::PICKER_CYCLE[(idx + 1) % Self::PICKER_CYCLE.len()]
    }
}

#[derive(Clone, Debug)]
pub struct HistoryItem {
    pub id: i64,
    pub kind: ClipKind,
    pub text: Option<String>,
    pub files: Vec<PathBuf>,
    pub image_rel_path: Option<String>,
    pub image_type: Option<String>,
    pub thumb_rel_path: Option<String>,
    pub source_app: Option<String>,
    pub source_bundle: Option<String>,
    pub created_at: i64,
    pub last_used_at: i64,
    pub use_count: i64,
    pub pinned: bool,
}

impl HistoryItem {
    pub fn preview(&self) -> String {
        match self.kind {
            ClipKind::Text => self
                .text
                .as_deref()
                .unwrap_or("")
                .lines()
                .find(|l| !l.trim().is_empty())
                .unwrap_or("")
                .trim()
                .to_string(),
            ClipKind::Image => "图片".to_string(),
            ClipKind::Files => self
                .files
                .first()
                .and_then(|p| p.file_name())
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default(),
        }
    }

    pub fn is_link(&self) -> bool {
        self.kind == ClipKind::Text
            && self
                .text
                .as_deref()
                .map(|t| {
                    let t = t.trim();
                    (t.starts_with("http://") || t.starts_with("https://"))
                        && !t.contains(char::is_whitespace)
                })
                .unwrap_or(false)
    }

    pub fn color_rgb(&self) -> Option<u32> {
        if self.kind != ClipKind::Text {
            return None;
        }
        let raw = self.text.as_deref()?.trim();
        let hex = raw.strip_prefix('#')?;
        match hex.len() {
            3 => {
                let mut rgb = 0u32;
                for ch in hex.chars() {
                    let v = ch.to_digit(16)?;
                    rgb = (rgb << 8) | (v * 17);
                }
                Some(rgb)
            }
            6 => u32::from_str_radix(hex, 16).ok(),
            8 => u32::from_str_radix(&hex[..6], 16).ok(),
            _ => None,
        }
    }

    pub fn is_code(&self) -> bool {
        if self.kind != ClipKind::Text || self.is_link() || self.color_rgb().is_some() {
            return false;
        }
        let Some(t) = self.text.as_deref() else {
            return false;
        };
        let trimmed = t.trim();
        if trimmed.is_empty() {
            return false;
        }
        let code_tokens = [
            "fn ", "pub fn ", "const ", "let ", "import ", "export ", "class ", "struct ",
            "impl ", "def ", "SELECT ", "FROM ", "curl ", "git ", "cargo ", "npm ", "=>", "::",
            "</", "();", "{}",
        ];
        if code_tokens.iter().any(|tok| trimmed.contains(tok)) {
            return true;
        }
        let lines = trimmed.lines().count();
        lines >= 2 && (trimmed.contains('{') && trimmed.contains('}'))
    }

    pub fn category_label(&self) -> &'static str {
        match self.kind {
            ClipKind::Image => "图片",
            ClipKind::Files => "文件",
            ClipKind::Text => {
                if self.is_link() {
                    "链接"
                } else if self.color_rgb().is_some() {
                    "颜色"
                } else if self.is_code() {
                    "代码"
                } else {
                    "文本"
                }
            }
        }
    }

    pub fn matches_category(&self, cat: ContentCategory) -> bool {
        match cat {
            ContentCategory::All => true,
            ContentCategory::Pinned => self.pinned,
            ContentCategory::Frequent => self.use_count >= 2 || self.pinned,
            ContentCategory::Image => self.kind == ClipKind::Image,
            ContentCategory::Files => self.kind == ClipKind::Files,
            ContentCategory::Link => self.is_link(),
            ContentCategory::Color => self.color_rgb().is_some(),
            ContentCategory::Code => self.is_code(),
            ContentCategory::Text => {
                self.kind == ClipKind::Text
                    && !self.is_link()
                    && self.color_rgb().is_none()
                    && !self.is_code()
            }
        }
    }

    pub fn char_count(&self) -> usize {
        self.text
            .as_deref()
            .map(|t| t.chars().count())
            .unwrap_or(0)
    }

    pub fn line_count(&self) -> usize {
        self.text
            .as_deref()
            .map(|t| t.lines().count().max(1))
            .unwrap_or(0)
    }

    pub fn display_source(&self) -> Option<String> {
        self.source_app
            .clone()
            .or_else(|| self.source_bundle.clone())
    }
}

pub fn now_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub fn hash_bytes(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn hash_text(text: &str) -> String {
    hash_bytes(text.as_bytes())
}

pub fn hash_paths(paths: &[PathBuf]) -> String {
    let joined = paths
        .iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("\n");
    hash_text(&joined)
}

pub fn relative_time(ts: i64, now: i64) -> String {
    let diff = (now - ts).max(0);
    if diff < 60 {
        "刚刚".to_string()
    } else if diff < 3600 {
        format!("{} 分钟前", diff / 60)
    } else if diff < 86400 {
        format!("{} 小时前", diff / 3600)
    } else if diff < 86400 * 30 {
        format!("{} 天前", diff / 86400)
    } else {
        let days = diff / 86400;
        format!("{} 个月前", days / 30)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_text(text: &str) -> HistoryItem {
        HistoryItem {
            id: 1,
            kind: ClipKind::Text,
            text: Some(text.to_string()),
            files: Vec::new(),
            image_rel_path: None,
            image_type: None,
            thumb_rel_path: None,
            source_app: None,
            source_bundle: None,
            created_at: 1000,
            last_used_at: 1000,
            use_count: 0,
            pinned: false,
        }
    }

    #[test]
    fn relative_time_boundaries() {
        assert_eq!(relative_time(1000, 1010), "刚刚");
        assert_eq!(relative_time(1000, 1120), "2 分钟前");
        assert_eq!(relative_time(1000, 8200), "2 小时前");
        assert_eq!(relative_time(1000, 1000 + 3 * 86400), "3 天前");
    }

    #[test]
    fn hash_is_stable_and_content_sensitive() {
        assert_eq!(hash_text("hello"), hash_text("hello"));
        assert_ne!(hash_text("hello"), hash_text("hellp"));
    }

    #[test]
    fn kind_roundtrip() {
        assert_eq!(ClipKind::from_str(ClipKind::Image.as_str()), ClipKind::Image);
        assert_eq!(ClipKind::from_str(ClipKind::Files.as_str()), ClipKind::Files);
        assert_eq!(ClipKind::from_str("text"), ClipKind::Text);
    }

    #[test]
    fn classification_detects_color_link_code() {
        assert_eq!(sample_text("#2563EB").color_rgb(), Some(0x2563EB));
        assert_eq!(sample_text("#f0a").color_rgb(), Some(0xFF00AA));
        assert!(sample_text("https://example.com").is_link());
        assert!(sample_text("pub fn main() { println!(\"hi\"); }").is_code());
        assert_eq!(sample_text("你好世界").category_label(), "文本");
    }
}
