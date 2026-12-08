use crate::domain::S3Config;
use std::path::{Path, PathBuf};

/// The bucket settings sit next to the theme; the keys never do - they are in
/// the system keyring (data/s3/creds.rs).
pub struct S3ConfigStore {
    path: PathBuf,
    serial: std::sync::Mutex<()>,
}

impl S3ConfigStore {
    pub fn new(config_dir: &Path) -> Self {
        Self {
            path: config_dir.join("s3.json"),
            serial: std::sync::Mutex::new(()),
        }
    }

    pub fn load_or_default(&self) -> S3Config {
        std::fs::read_to_string(&self.path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, cfg: &S3Config) -> anyhow::Result<()> {
        let _guard = self.serial.lock().unwrap();
        muzon_core::data::json_store::write_json_atomic(&self.path, cfg)
    }
}
