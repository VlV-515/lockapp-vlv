//! The files of the backups: where they are written and how the user chooses one.

use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind, Read, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

use lockapp_core::Backup;
use objc2::MainThreadMarker;
use objc2_app_kit::{NSModalResponseOK, NSOpenPanel};
use objc2_foundation::{NSArray, NSString, NSURL};
use objc2_uniform_type_identifiers::UTType;

use crate::applications::activate_self;

/// Writes a backup in the folder, without replacing another one. Returns the name of the file.
pub fn save(folder: &Path, data: &[u8]) -> io::Result<String> {
    for number in 1.. {
        let name = match number {
            1 => format!("Lockapp vlv backup.{}", Backup::EXTENSION),
            _ => format!("Lockapp vlv backup {number}.{}", Backup::EXTENSION),
        };
        let path = folder.join(&name);
        let mut file = match OpenOptions::new().write(true).create_new(true).mode(0o600).open(&path)
        {
            Err(error) if error.kind() == ErrorKind::AlreadyExists => continue,
            file => file?,
        };
        if let Err(error) = file.write_all(data).and_then(|()| file.sync_all()) {
            // Half a backup is worse than none.
            let _ = fs::remove_file(&path);
            return Err(error);
        }
        return Ok(name);
    }
    unreachable!("the numbers do not end")
}

/// Reads a file, but not one too large to be a backup.
pub fn load(path: &Path) -> io::Result<Vec<u8>> {
    let mut data = Vec::new();
    File::open(path)?.take(Backup::MAX_FILE).read_to_end(&mut data)?;
    Ok(data)
}

/// Lets the user choose a backup, starting in the folder.
pub fn pick(title: &str, folder: Option<&Path>, mtm: MainThreadMarker) -> Option<PathBuf> {
    let panel = NSOpenPanel::openPanel(mtm);
    panel.setTitle(Some(&NSString::from_str(title)));
    panel.setMessage(Some(&NSString::from_str(title)));
    if let Some(folder) = folder {
        let folder = NSURL::fileURLWithPath(&NSString::from_str(&folder.to_string_lossy()));
        panel.setDirectoryURL(Some(&folder));
    }
    panel.setAllowsMultipleSelection(false);
    panel.setCanChooseFiles(true);
    panel.setCanChooseDirectories(false);
    if let Some(kind) = UTType::typeWithFilenameExtension(&NSString::from_str(Backup::EXTENSION)) {
        panel.setAllowedContentTypes(&NSArray::from_retained_slice(&[kind]));
    }
    activate_self(mtm);
    if panel.runModal() != NSModalResponseOK {
        return None;
    }
    Some(PathBuf::from(panel.URLs().firstObject()?.path()?.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_backup_never_replaces_another() {
        let folder = std::env::temp_dir().join(format!("lockapp-backup-{}", std::process::id()));
        fs::create_dir(&folder).unwrap();
        assert_eq!(save(&folder, b"one").unwrap(), "Lockapp vlv backup.lockappvlv");
        assert_eq!(save(&folder, b"two").unwrap(), "Lockapp vlv backup 2.lockappvlv");
        assert_eq!(load(&folder.join("Lockapp vlv backup.lockappvlv")).unwrap(), b"one");
        assert_eq!(load(&folder.join("Lockapp vlv backup 2.lockappvlv")).unwrap(), b"two");
        fs::remove_dir_all(&folder).unwrap();
        assert!(save(&folder, b"three").is_err());
    }
}
