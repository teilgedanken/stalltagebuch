use std::path::PathBuf;

/// Resolve an XDG home directory, ignoring relative XDG overrides as required by
/// the XDG Base Directory Specification.
fn resolve_xdg_home(variable: &str, home_fallback: &str) -> PathBuf {
    if let Some(path) = std::env::var_os(variable).map(PathBuf::from) {
        if path.is_absolute() {
            return path;
        }
    }

    if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
        if home.is_absolute() {
            return home.join(home_fallback);
        }
    }

    log::warn!(
        "Neither {variable} nor an absolute HOME is available; using a directory under the current working directory"
    );
    std::env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join(home_fallback)
}

/// User data directory (`$XDG_DATA_HOME`, normally `~/.local/share`).
pub fn data_home() -> PathBuf {
    resolve_xdg_home("XDG_DATA_HOME", ".local/share")
}

/// User configuration directory (`$XDG_CONFIG_HOME`, normally `~/.config`).
pub fn config_home() -> PathBuf {
    resolve_xdg_home("XDG_CONFIG_HOME", ".config")
}
