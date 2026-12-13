pub mod m3u8_settings {

    use serde::{Deserialize, Serialize};
    use std::{fs, io, path::Path};

    #[derive(Debug, Serialize, Deserialize)]
    #[serde(default)]
    pub struct Settings {
        pub download_path: String,
        pub max_workers: usize,
        pub retry_attempts: usize,
        pub use_streamed_download: bool,
    }

    impl Default for Settings {
        fn default() -> Self {
            Settings {
                download_path: String::from("downloads"),
                max_workers: 7,
                retry_attempts: 3,
                use_streamed_download: false,
            }
        }
    }
    pub const DEFAULT_SETTINGS_PATH: &str = "settings.json";

    impl Settings {
        pub fn load(p: impl AsRef<Path>) -> io::Result<Self> {
            let d = p.as_ref();
            if !d.exists() {
                let default = Settings::default();
                let w = default.save(&d);
                if let Err(e) = w {
                    return Err(e);
                }
                return Ok(default);
            }
            let content = fs::read_to_string(d)?;
            let settings = serde_json::from_str(&content);
            if settings.is_err() {
                panic!("Failed to parse settings file: {}", settings.unwrap_err());
            }
            Ok(settings.unwrap())
        }
        pub fn save(&self, p: impl AsRef<Path>) -> io::Result<()> {
            let d = p.as_ref();
            let content = serde_json::to_string_pretty(self).unwrap();
            fs::write(d, content)?;
            Ok(())
        }
    }
}
