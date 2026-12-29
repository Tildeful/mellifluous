use std::path::{Path, PathBuf};

pub fn newest_log(dir: &Path) -> Option<PathBuf> {
    std::fs::read_dir(dir)
        .ok()?
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| path.extension() == Some("log".as_ref()))
        .max_by_key(|path| path.metadata().and_then(|m| m.modified()).ok())
}