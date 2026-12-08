use std::io::Write;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

/// Atomically replaces JSON using an exclusively created sibling temporary file.
pub fn write_json_atomic<T: serde::Serialize>(path: &Path, value: &T) -> anyhow::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    static SERIAL: AtomicU64 = AtomicU64::new(0);
    let json = serde_json::to_vec_pretty(value)?;
    let temp = path.with_extension(format!(
        "{}.{}.tmp",
        std::process::id(),
        SERIAL.fetch_add(1, Ordering::Relaxed)
    ));
    let mut created = false;
    let result = (|| -> anyhow::Result<()> {
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)?;
        created = true;
        file.write_all(&json)?;
        file.sync_all()?;
        drop(file);
        std::fs::rename(&temp, path)?;
        Ok(())
    })();
    if created && result.is_err() {
        let _ = std::fs::remove_file(temp);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn concurrent_writes_leave_complete_json_and_ignore_foreign_temporary() {
        let dir = crate::testing::scratch_dir("json-concurrent-writes");
        let path = dir.join("session.json");
        let foreign = path.with_extension("json.tmp");
        std::fs::write(&foreign, b"foreign data").unwrap();
        std::thread::scope(|scope| {
            for i in 0..16 {
                let path = &path;
                scope.spawn(move || write_json_atomic(path, &vec![i; 1024]).unwrap());
            }
        });
        let saved: Vec<usize> = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(saved.len(), 1024);
        assert!(saved.iter().all(|i| *i == saved[0]));
        assert_eq!(std::fs::read(&foreign).unwrap(), b"foreign data");
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 2);
    }
}
