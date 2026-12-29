//! Shared application-data paths and crash-safe JSON persistence.
use serde::Serialize;
use std::io;
use std::path::{Path, PathBuf};

pub fn data_path(file: &str) -> PathBuf {
    PathBuf::from(std::env::var("APPDATA").unwrap_or_default()).join("unpark-cpu").join(file)
}

/// Write via a sibling temp file and rename, so an interrupted write never leaves
/// a truncated config or backup behind.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    std::fs::write(&tmp, bytes)?;
    if let Err(e) = std::fs::rename(&tmp, path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    Ok(())
}

pub fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    let json = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    write_atomic(path, json.as_bytes()).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    #[test]
    fn atomic_write_replaces_existing_file_without_leftover_temp() {
        // Use a workspace-relative directory: the sandbox gives build/test
        // processes a low integrity label, which cannot write to system %TEMP%.
        let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join(format!("store-test-{}", std::process::id()));
        let path = dir.join("a.json");
        super::write_json(&path, &serde_json::json!({"a": 1})).unwrap();
        super::write_json(&path, &serde_json::json!({"a": 2})).unwrap();
        let s = std::fs::read_to_string(&path).unwrap();
        assert!(s.contains("\"a\": 2"));
        assert!(!dir.join("a.json.tmp").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
