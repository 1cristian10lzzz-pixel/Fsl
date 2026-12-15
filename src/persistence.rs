use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// Replaces a save file only after its new contents have been written and synced.
/// The previous valid file is copied to a sibling .bak file before replacement.
pub fn atomic_write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(parent) = path.parent().filter(|parent| !parent.as_os_str().is_empty()) {
        fs::create_dir_all(parent)?;
    }

    let temporary = PathBuf::from(format!("{}.tmp", path.display()));
    let backup = PathBuf::from(format!("{}.bak", path.display()));

    let mut file = OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .open(&temporary)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    drop(file);

    if path.exists() {
        fs::copy(path, &backup)?;
        File::open(&backup)?.sync_all()?;
    }

    match fs::rename(&temporary, path) {
        Ok(()) => {}
        Err(rename_error) if path.exists() => {
            // Windows does not replace an existing destination on rename.
            // The previous contents are already preserved in .bak.
            fs::remove_file(path)?;
            fs::rename(&temporary, path).map_err(|_| rename_error)?;
        }
        Err(error) => return Err(error),
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn atomic_write_keeps_the_previous_version_as_backup() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let folder = std::env::temp_dir().join(format!(
            "fsl-persistence-{}-{unique}",
            std::process::id()
        ));
        fs::create_dir_all(&folder).unwrap();
        let path = folder.join("world-save.json");
        let backup = PathBuf::from(format!("{}.bak", path.display()));

        atomic_write(&path, b"first save").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"first save");

        atomic_write(&path, b"second save").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"second save");
        assert_eq!(fs::read(&backup).unwrap(), b"first save");

        fs::remove_dir_all(folder).unwrap();
    }
}
