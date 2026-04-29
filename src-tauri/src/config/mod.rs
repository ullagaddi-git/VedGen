pub mod schema;
pub use schema::*;

use anyhow::{anyhow, Context, Result};
use std::fs;
use std::path::{Path, PathBuf};

/// `%APPDATA%\LoupeX` on Windows. Falls back to `$HOME/.config/LoupeX` elsewhere
/// so unit tests on non-Windows hosts can still exercise the read/write logic.
pub fn loupex_data_dir() -> Result<PathBuf> {
    #[cfg(windows)]
    {
        let appdata = std::env::var_os("APPDATA")
            .ok_or_else(|| anyhow!("APPDATA environment variable not set"))?;
        Ok(PathBuf::from(appdata).join("LoupeX"))
    }
    #[cfg(not(windows))]
    {
        let home = std::env::var_os("HOME")
            .ok_or_else(|| anyhow!("HOME environment variable not set"))?;
        Ok(PathBuf::from(home).join(".config").join("LoupeX"))
    }
}

pub fn config_path(data_dir: &Path) -> PathBuf {
    data_dir.join("config.json")
}

/// Read the persisted config, clamping numeric fields into valid ranges.
/// Falls back to [`LoupeXConfig::default`] (and writes it) if the file is
/// missing, unreadable, or contains invalid JSON.
pub fn read_or_init(data_dir: &Path) -> LoupeXConfig {
    let path = config_path(data_dir);
    match try_read(&path) {
        Ok(cfg) => cfg.sanitized(),
        Err(e) => {
            log::warn!(
                "config read failed at {}: {:#}; writing defaults",
                path.display(),
                e
            );
            let defaults = LoupeXConfig::default();
            if let Err(e) = write(data_dir, &defaults) {
                log::error!("failed to write default config: {:#}", e);
            }
            defaults
        }
    }
}

fn try_read(path: &Path) -> Result<LoupeXConfig> {
    let s = fs::read_to_string(path)
        .with_context(|| format!("reading {}", path.display()))?;
    let cfg: LoupeXConfig =
        serde_json::from_str(&s).with_context(|| "parsing config json")?;
    Ok(cfg)
}

/// Write `cfg` atomically (temp file + rename) so a crash mid-write cannot
/// leave an empty or truncated config.json.
pub fn write(data_dir: &Path, cfg: &LoupeXConfig) -> Result<()> {
    fs::create_dir_all(data_dir)
        .with_context(|| format!("creating {}", data_dir.display()))?;
    let path = config_path(data_dir);
    let tmp = path.with_extension("json.tmp");
    let body = serde_json::to_string_pretty(cfg)?;
    fs::write(&tmp, body).with_context(|| format!("writing {}", tmp.display()))?;
    fs::rename(&tmp, &path).with_context(|| format!("renaming to {}", path.display()))?;
    Ok(())
}
