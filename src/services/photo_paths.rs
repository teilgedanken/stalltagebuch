#[cfg(target_os = "linux")]
use std::path::Path;
use std::path::PathBuf;

pub fn photo_storage_root() -> PathBuf {
    #[cfg(target_os = "android")]
    {
        PathBuf::from("/storage/emulated/0/Android/data/de.teilgedanken.stalltagebuch/files/photos")
    }

    #[cfg(target_os = "linux")]
    {
        super::linux_paths::data_home()
            .join("stalltagebuch")
            .join("photos")
    }

    #[cfg(not(any(target_os = "android", target_os = "linux")))]
    {
        PathBuf::from("./photos")
    }
}

pub fn original_relative_path(uuid: &str) -> String {
    format!("{uuid}.jpg")
}

pub fn original_absolute_path(uuid: &str) -> PathBuf {
    photo_storage_root().join(original_relative_path(uuid))
}

pub fn relative_to_absolute(relative_path: &str) -> PathBuf {
    photo_storage_root().join(relative_path)
}

pub fn ensure_photo_storage_dir() -> Result<(), std::io::Error> {
    let root = photo_storage_root();

    #[cfg(target_os = "linux")]
    migrate_legacy_photo_storage(&root)?;

    std::fs::create_dir_all(root)
}

/// Move the old working-directory photo store into its stable XDG location on
/// the first Linux launch. File names remain unchanged, so database paths keep
/// resolving. If the move crosses filesystems, copy through a staging directory
/// and leave the legacy directory untouched as a safety copy.
#[cfg(target_os = "linux")]
fn migrate_legacy_photo_storage(root: &Path) -> Result<(), std::io::Error> {
    let legacy = Path::new("./photos");
    if !legacy.is_dir() || root.exists() {
        return Ok(());
    }

    let parent = root.parent().ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "photo storage root has no parent directory",
        )
    })?;
    std::fs::create_dir_all(parent)?;

    if std::fs::rename(legacy, root).is_ok() {
        return Ok(());
    }

    let staging = parent.join(".stalltagebuch-photos-migration");
    if staging.exists() {
        std::fs::remove_dir_all(&staging)?;
    }

    if let Err(error) = copy_directory(legacy, &staging) {
        let _ = std::fs::remove_dir_all(&staging);
        return Err(error);
    }

    std::fs::rename(&staging, root)?;
    log::info!(
        "Copied legacy photo storage from {} to {}",
        legacy.display(),
        root.display()
    );
    Ok(())
}

#[cfg(target_os = "linux")]
fn copy_directory(source: &Path, destination: &Path) -> Result<(), std::io::Error> {
    std::fs::create_dir_all(destination)?;

    for entry in std::fs::read_dir(source)? {
        let entry = entry?;
        let file_type = entry.file_type()?;
        let target = destination.join(entry.file_name());

        if file_type.is_dir() {
            copy_directory(&entry.path(), &target)?;
        } else if file_type.is_file() {
            std::fs::copy(entry.path(), target)?;
        }
    }

    Ok(())
}
