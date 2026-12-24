//! Persistence of [`SpacetimeSettings`] to a JSON config file.
//!
//! The file is stored in the app's data directory so that settings survive
//! across app restarts.

use crate::error::AppError;
use crate::models::SpacetimeSettings;

const SETTINGS_FILE: &str = "spacetime_settings.json";

fn settings_path() -> std::path::PathBuf {
    #[cfg(target_os = "android")]
    {
        let dir = std::path::PathBuf::from(
            "/storage/emulated/0/Android/data/de.teilgedanken.stalltagebuch/files",
        );
        dir.join(SETTINGS_FILE)
    }
    #[cfg(target_os = "linux")]
    {
        crate::services::linux_paths::config_home()
            .join("stalltagebuch")
            .join(SETTINGS_FILE)
    }
    #[cfg(not(any(target_os = "android", target_os = "linux")))]
    {
        let dir = std::path::PathBuf::from(".");
        dir.join(SETTINGS_FILE)
    }
}

#[cfg(target_os = "linux")]
fn migrate_legacy_settings(path: &std::path::Path) -> Result<(), AppError> {
    if path.exists() {
        return Ok(());
    }

    let legacy = std::path::Path::new(SETTINGS_FILE);
    if !legacy.is_file() {
        return Ok(());
    }

    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    match std::fs::rename(legacy, path) {
        Ok(()) => Ok(()),
        Err(_) => {
            // Cross-filesystem moves are possible when the old file was in a
            // different working directory or mount; preserve it as a fallback.
            std::fs::copy(legacy, path)?;
            Ok(())
        }
    }
}

/// Load settings from disk.  Returns `Default::default()` if the file does
/// not exist yet.
pub fn load_spacetime_settings() -> Result<SpacetimeSettings, AppError> {
    let path = settings_path();
    #[cfg(target_os = "linux")]
    migrate_legacy_settings(&path)?;

    if !path.exists() {
        return Ok(SpacetimeSettings::default());
    }
    let data = std::fs::read_to_string(&path)?;
    let settings: SpacetimeSettings =
        serde_json::from_str(&data).map_err(|e| AppError::Other(e.to_string()))?;
    Ok(settings)
}

/// Persist settings to disk.
pub fn save_spacetime_settings(settings: &SpacetimeSettings) -> Result<(), AppError> {
    let path = settings_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let json =
        serde_json::to_string_pretty(settings).map_err(|e| AppError::Other(e.to_string()))?;
    std::fs::write(&path, json)?;
    Ok(())
}
