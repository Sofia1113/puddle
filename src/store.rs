use crate::model::{now_unix, ClipKind, HistoryItem};
use rusqlite::{params, Connection};
use std::path::{Path, PathBuf};

pub const MAX_ITEMS: i64 = 1000;

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS items (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    kind TEXT NOT NULL,
    text TEXT,
    files TEXT,
    image_rel_path TEXT,
    image_type TEXT,
    thumb_rel_path TEXT,
    source_app TEXT,
    source_bundle TEXT,
    hash TEXT NOT NULL UNIQUE,
    created_at INTEGER NOT NULL,
    last_used_at INTEGER NOT NULL,
    use_count INTEGER NOT NULL DEFAULT 0,
    pinned INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS idx_items_activity ON items(pinned DESC, last_used_at DESC);
";

pub struct Captured {
    pub kind: ClipKind,
    pub text: Option<String>,
    pub files: Vec<PathBuf>,
    pub image_bytes: Option<Vec<u8>>,
    pub image_type: Option<String>,
    pub hash: String,
}

pub struct Store {
    conn: Connection,
    images_dir: PathBuf,
    max_items: i64,
}

impl Store {
    pub fn open(db_path: &Path, images_dir: PathBuf) -> rusqlite::Result<Self> {
        Self::open_with_max(db_path, images_dir, MAX_ITEMS)
    }

    pub fn open_with_max(db_path: &Path, images_dir: PathBuf, max_items: i64) -> rusqlite::Result<Self> {
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent).ok();
        }
        std::fs::create_dir_all(&images_dir).ok();
        let conn = Connection::open(db_path)?;
        conn.execute_batch(SCHEMA)?;
        migrate(&conn)?;
        Ok(Self { conn, images_dir, max_items: max_items.max(1) })
    }

    #[cfg(test)]
    pub fn open_in_memory(images_dir: PathBuf) -> rusqlite::Result<Self> {
        std::fs::create_dir_all(&images_dir).ok();
        let conn = Connection::open_in_memory()?;
        conn.execute_batch(SCHEMA)?;
        migrate(&conn)?;
        Ok(Self { conn, images_dir, max_items: MAX_ITEMS })
    }

    pub fn insert_captured(&mut self, cap: &Captured, source_app: Option<&str>, source_bundle: Option<&str>) -> rusqlite::Result<i64> {
        let now = now_unix();
        let files_json = if cap.files.is_empty() {
            None
        } else {
            Some(
                serde_json::to_string(&cap.files.iter().map(|p| p.to_string_lossy().into_owned()).collect::<Vec<_>>())
                    .unwrap_or_else(|_| "[]".to_string()),
            )
        };
        let mut image_rel: Option<String> = None;
        let mut thumb_rel: Option<String> = None;
        let mut stored_type: Option<String> = cap.image_type.clone();
        if let (Some(bytes), Some(ty)) = (&cap.image_bytes, &cap.image_type) {
            let short = &cap.hash[..16.min(cap.hash.len())];
            match normalize_image_to_png(bytes, ty) {
                Some(png) => {
                    let rel = format!("{short}.png");
                    let path = self.images_dir.join(&rel);
                    if !path.exists() {
                        std::fs::write(&path, &png).ok();
                    }
                    if let Some(thumb) = make_thumbnail(&png, 144) {
                        let trel = format!("thumb-{short}.png");
                        let tpath = self.images_dir.join(&trel);
                        if !tpath.exists() {
                            std::fs::write(&tpath, &thumb).ok();
                        }
                        thumb_rel = Some(trel);
                    }
                    image_rel = Some(rel);
                    stored_type = Some("public.png".to_string());
                }
                None => {
                    let ext = if ty.contains("png") { "png" } else { "tiff" };
                    let rel = format!("{short}.{ext}");
                    let path = self.images_dir.join(&rel);
                    if !path.exists() {
                        std::fs::write(&path, bytes).ok();
                    }
                    image_rel = Some(rel);
                }
            }
        }
        self.conn.execute(
            "INSERT INTO items (kind, text, files, image_rel_path, image_type, thumb_rel_path, source_app, source_bundle, hash, created_at, last_used_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?10)
             ON CONFLICT(hash) DO UPDATE SET last_used_at = excluded.last_used_at, created_at = excluded.created_at,
                 source_app = excluded.source_app, source_bundle = excluded.source_bundle",
            params![
                cap.kind.as_str(),
                cap.text,
                files_json,
                image_rel,
                stored_type,
                thumb_rel,
                source_app,
                source_bundle,
                cap.hash,
                now
            ],
        )?;
        let id: i64 = self.conn.query_row("SELECT id FROM items WHERE hash = ?1", params![cap.hash], |r| r.get(0))?;
        self.prune()?;
        Ok(id)
    }

    pub fn prune_now(&mut self) -> rusqlite::Result<()> {
        self.prune()
    }

    fn prune(&mut self) -> rusqlite::Result<()> {
        let unpinned: i64 = self.conn.query_row("SELECT COUNT(*) FROM items WHERE pinned = 0", [], |r| r.get(0))?;
        let excess = unpinned - self.max_items;
        if excess > 0 {
            self.conn.execute(
                "DELETE FROM items WHERE pinned = 0 AND id IN (SELECT id FROM items WHERE pinned = 0 ORDER BY last_used_at ASC LIMIT ?1)",
                params![excess],
            )?;
        }
        Ok(())
    }

    pub fn list(&self, search: &str) -> rusqlite::Result<Vec<HistoryItem>> {
        let q = search.trim();
        let mut stmt = if q.is_empty() {
            self.conn.prepare(
                "SELECT id, kind, text, files, image_rel_path, image_type, source_app, source_bundle, created_at, last_used_at, use_count, pinned, thumb_rel_path
                 FROM items ORDER BY pinned DESC, last_used_at DESC LIMIT 500",
            )?
        } else {
            self.conn.prepare(
                "SELECT id, kind, text, files, image_rel_path, image_type, source_app, source_bundle, created_at, last_used_at, use_count, pinned, thumb_rel_path
                 FROM items WHERE text LIKE ?1 ESCAPE '\\' OR files LIKE ?1 ESCAPE '\\' OR source_app LIKE ?1 ESCAPE '\\'
                 ORDER BY pinned DESC, last_used_at DESC LIMIT 500",
            )?
        };
        let rows = if q.is_empty() {
            stmt.query_map([], row_to_item)
        } else {
            let like = format!("%{}%", escape_like(q));
            stmt.query_map(params![like], row_to_item)
        }?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn touch_use(&self, id: i64) -> rusqlite::Result<()> {
        self.conn.execute(
            "UPDATE items SET last_used_at = ?2, use_count = use_count + 1 WHERE id = ?1",
            params![id, now_unix()],
        )?;
        Ok(())
    }

    pub fn set_pinned(&self, id: i64, pinned: bool) -> rusqlite::Result<()> {
        self.conn.execute("UPDATE items SET pinned = ?2 WHERE id = ?1", params![id, pinned as i64])?;
        Ok(())
    }

    pub fn delete(&self, id: i64) -> rusqlite::Result<()> {
        self.conn.execute("DELETE FROM items WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn clear_unpinned(&self) -> rusqlite::Result<()> {
        self.conn.execute("DELETE FROM items WHERE pinned = 0", [])?;
        Ok(())
    }

    pub fn image_abs_path(&self, rel: &str) -> PathBuf {
        self.images_dir.join(rel)
    }
}

fn escape_like(s: &str) -> String {
    s.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_")
}

fn migrate(conn: &Connection) -> rusqlite::Result<()> {
    let mut stmt = conn.prepare("PRAGMA table_info(items)")?;
    let cols: Vec<String> = stmt
        .query_map([], |r| r.get::<_, String>(1))?
        .collect::<Result<Vec<_>, _>>()?;
    if !cols.iter().any(|c| c == "thumb_rel_path") {
        conn.execute("ALTER TABLE items ADD COLUMN thumb_rel_path TEXT", [])?;
    }
    Ok(())
}

fn normalize_image_to_png(bytes: &[u8], type_str: &str) -> Option<Vec<u8>> {
    if type_str.contains("png") {
        return Some(bytes.to_vec());
    }
    let img = image::load_from_memory(bytes).ok()?;
    let mut out = Vec::new();
    img.write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png)
        .ok()?;
    Some(out)
}

fn make_thumbnail(png_bytes: &[u8], max_dim: u32) -> Option<Vec<u8>> {
    let img = image::load_from_memory(png_bytes).ok()?;
    let thumb = img.thumbnail(max_dim, max_dim);
    let mut out = Vec::new();
    thumb
        .write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png)
        .ok()?;
    Some(out)
}

fn row_to_item(row: &rusqlite::Row) -> rusqlite::Result<HistoryItem> {
    let kind_s: String = row.get(1)?;
    let files_json: Option<String> = row.get(3)?;
    let files: Vec<PathBuf> = files_json
        .as_deref()
        .and_then(|j| serde_json::from_str::<Vec<String>>(j).ok())
        .map(|v| v.into_iter().map(PathBuf::from).collect())
        .unwrap_or_default();
    Ok(HistoryItem {
        id: row.get(0)?,
        kind: ClipKind::from_str(&kind_s),
        text: row.get(2)?,
        files,
        image_rel_path: row.get(4)?,
        image_type: row.get(5)?,
        thumb_rel_path: row.get(12)?,
        source_app: row.get(6)?,
        source_bundle: row.get(7)?,
        created_at: row.get(8)?,
        last_used_at: row.get(9)?,
        use_count: row.get(10)?,
        pinned: row.get::<_, i64>(11)? != 0,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::hash_text;

    fn temp_store() -> Store {
        let dir = std::env::temp_dir().join(format!("puddle-test-{}", std::process::id()));
        Store::open_in_memory(dir).unwrap()
    }

    fn text_cap(text: &str) -> Captured {
        Captured {
            kind: ClipKind::Text,
            text: Some(text.to_string()),
            files: Vec::new(),
            image_bytes: None,
            image_type: None,
            hash: hash_text(text),
        }
    }

    #[test]
    fn insert_dedups_by_hash_and_bumps_to_top() {
        let mut store = temp_store();
        store.insert_captured(&text_cap("alpha"), Some("AppA"), None).unwrap();
        store.insert_captured(&text_cap("beta"), Some("AppA"), None).unwrap();
        store.insert_captured(&text_cap("alpha"), Some("AppA"), None).unwrap();
        let items = store.list("").unwrap();
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].preview(), "alpha");
    }

    #[test]
    fn search_filters_by_text() {
        let mut store = temp_store();
        store.insert_captured(&text_cap("hello world"), None, None).unwrap();
        store.insert_captured(&text_cap("goodbye"), None, None).unwrap();
        let items = store.list("wor").unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].preview(), "hello world");
    }

    #[test]
    fn image_insert_creates_thumbnail() {
        use std::io::Cursor;
        let mut store = temp_store();
        let img = image::RgbaImage::from_pixel(320, 160, image::Rgba([200, 30, 30, 255]));
        let mut png = Vec::new();
        img.write_to(&mut Cursor::new(&mut png), image::ImageFormat::Png).unwrap();
        let cap = Captured {
            kind: ClipKind::Image,
            text: None,
            files: Vec::new(),
            image_bytes: Some(png),
            image_type: Some("public.png".to_string()),
            hash: crate::model::hash_text("img-thumb-test"),
        };
        store.insert_captured(&cap, None, None).unwrap();
        let items = store.list("").unwrap();
        assert_eq!(items.len(), 1);
        let thumb_rel = items[0].thumb_rel_path.clone().expect("thumbnail path stored");
        let thumb_path = store.image_abs_path(&thumb_rel);
        let thumb_img = image::open(&thumb_path).unwrap();
        assert!(thumb_img.width() <= 144 && thumb_img.height() <= 144);
        assert!(items[0].image_rel_path.is_some());
    }

    #[test]
    fn clear_unpinned_keeps_pinned() {
        let mut store = temp_store();
        let id = store.insert_captured(&text_cap("keep"), None, None).unwrap();
        store.insert_captured(&text_cap("drop"), None, None).unwrap();
        store.set_pinned(id, true).unwrap();
        store.clear_unpinned().unwrap();
        let items = store.list("").unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].preview(), "keep");
        assert!(items[0].pinned);
    }
}
