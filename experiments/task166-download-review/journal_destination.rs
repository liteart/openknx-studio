// SPDX-License-Identifier: Apache-2.0
//! One private local reservation. Failures retain empty or partial evidence.
use super::Error;
use nix::{
    fcntl::{OFlag, open, openat},
    sys::stat::{Mode, fchmod},
    unistd::geteuid,
};
use sha2::{Digest, Sha256};
use std::{
    fs::File,
    os::unix::fs::{FileExt, MetadataExt},
    path::{Component, Path, PathBuf},
};

const NAME: &str = "download-steps.jsonl";
const LIMIT: usize = 65_536;
const BLOCK: usize = 4096;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Stamp {
    identity: (u64, u64),
    length: u64,
    modified: (i64, i64),
    changed: (i64, i64),
}

fn stamp(file: &File, directory: bool) -> Result<Stamp, Error> {
    if geteuid().as_raw() == 0 {
        return Err(Error::OperatorRequired);
    }
    let metadata = file.metadata().map_err(|_| Error::Io)?;
    let expected_mode = if directory { 0o700 } else { 0o600 };
    let invalid_type = if directory {
        !metadata.is_dir()
    } else {
        !metadata.is_file() || metadata.nlink() != 1 || metadata.len() > LIMIT as u64
    };
    if metadata.uid() != geteuid().as_raw()
        || metadata.mode() & 0o7777 != expected_mode
        || invalid_type
    {
        return Err(Error::Denied);
    }
    crate::macos_config::no_granting_acl(file).map_err(|_| Error::Denied)?;
    Ok(Stamp {
        identity: (metadata.dev(), metadata.ino()),
        length: metadata.len(),
        modified: (metadata.mtime(), metadata.mtime_nsec()),
        changed: (metadata.ctime(), metadata.ctime_nsec()),
    })
}

fn directory(path: &Path) -> Result<File, Error> {
    // Inspect every supplied component without following symbolic links.
    // Ancestors may have ordinary system permissions. Only the selected
    // destination itself must be private and owned by the operator.
    if !path.is_absolute() || path.as_os_str().len() > 4096 || path.components().count() > 64 {
        return Err(Error::Denied);
    }
    let flags = OFlag::O_RDONLY
        | OFlag::O_DIRECTORY
        | OFlag::O_NOFOLLOW
        | OFlag::O_CLOEXEC
        | OFlag::O_NONBLOCK;
    let mut parent = File::from(open("/", flags, Mode::empty()).map_err(|_| Error::Denied)?);
    for component in path.components() {
        match component {
            Component::Normal(name) => {
                parent = File::from(
                    openat(&parent, name, flags, Mode::empty()).map_err(|_| Error::Denied)?,
                )
            }
            Component::RootDir | Component::CurDir => {}
            _ => return Err(Error::Denied),
        }
    }
    Ok(parent)
}

fn live(valid: &mut impl FnMut() -> bool) -> Result<(), Error> {
    if valid() { Ok(()) } else { Err(Error::Timeout) }
}

pub(super) struct Destination {
    path: PathBuf,
    directory: File,
    directory_stamp: Stamp,
    file: File,
    empty: Stamp,
}

impl Destination {
    pub(super) fn reserve(path: &Path) -> Result<Self, Error> {
        if geteuid().as_raw() == 0 {
            return Err(Error::OperatorRequired);
        }
        if path.as_os_str().is_empty() {
            return Err(Error::Denied);
        }
        let path = if path.is_absolute() {
            path.to_owned()
        } else {
            std::env::current_dir().map_err(|_| Error::Io)?.join(path)
        };
        let parent = directory(&path)?;
        let original = stamp(&parent, true)?;
        let file = File::from(
            openat(
                &parent,
                NAME,
                OFlag::O_RDWR
                    | OFlag::O_CREAT
                    | OFlag::O_EXCL
                    | OFlag::O_NOFOLLOW
                    | OFlag::O_NONBLOCK
                    | OFlag::O_CLOEXEC,
                Mode::S_IRUSR | Mode::S_IWUSR,
            )
            .map_err(|_| Error::Denied)?,
        );
        fchmod(&file, Mode::S_IRUSR | Mode::S_IWUSR).map_err(|_| Error::Io)?;
        let empty = stamp(&file, false)?;
        if empty.length != 0 {
            return Err(Error::Denied);
        }
        file.sync_all()
            .and_then(|_| parent.sync_all())
            .map_err(|_| Error::Io)?;
        let directory_stamp = stamp(&parent, true)?;
        if directory_stamp.identity != original.identity {
            return Err(Error::Denied);
        }
        let result = Self {
            path,
            directory: parent,
            directory_stamp,
            file,
            empty,
        };
        result.verify_empty()?;
        Ok(result)
    }

    fn check(&self, length: usize) -> Result<Stamp, Error> {
        if stamp(&self.directory, true)? != self.directory_stamp
            || stamp(&directory(&self.path)?, true)? != self.directory_stamp
        {
            return Err(Error::Denied);
        }
        let held = stamp(&self.file, false)?;
        if held.identity != self.empty.identity || held.length != length as u64 {
            return Err(Error::Denied);
        }
        let named = File::from(
            openat(
                &self.directory,
                NAME,
                OFlag::O_RDONLY | OFlag::O_NOFOLLOW | OFlag::O_NONBLOCK | OFlag::O_CLOEXEC,
                Mode::empty(),
            )
            .map_err(|_| Error::Denied)?,
        );
        if stamp(&named, false)? != held {
            return Err(Error::Denied);
        }
        Ok(held)
    }

    pub(super) fn verify_empty(&self) -> Result<(), Error> {
        if self.check(0)? != self.empty {
            return Err(Error::Denied);
        }
        Ok(())
    }

    pub(super) fn file(
        self,
        bytes: &[u8],
        expected: [u8; 32],
        mut valid: impl FnMut() -> bool,
    ) -> Result<(), Error> {
        live(&mut valid)?;
        self.verify_empty()?;
        if bytes.is_empty()
            || bytes.len() > LIMIT
            || <[u8; 32]>::from(Sha256::digest(bytes)) != expected
        {
            return Err(Error::InvalidReply);
        }
        let mut offset = 0;
        let mut written = self.empty;
        for block in bytes.chunks(BLOCK) {
            live(&mut valid)?;
            if self.check(offset)? != written {
                return Err(Error::Denied);
            }
            self.file
                .write_all_at(block, offset as u64)
                .map_err(|_| Error::Io)?;
            offset += block.len();
            written = self.check(offset)?;
            live(&mut valid)?;
            if self.check(offset)? != written {
                return Err(Error::Denied);
            }
        }
        live(&mut valid)?;
        self.file.sync_all().map_err(|_| Error::Io)?;
        live(&mut valid)?;
        self.directory.sync_all().map_err(|_| Error::Io)?;
        live(&mut valid)?;
        if self.check(bytes.len())? != written {
            return Err(Error::Denied);
        }
        let mut buffer = [0; BLOCK];
        for (index, block) in bytes.chunks(BLOCK).enumerate() {
            live(&mut valid)?;
            self.file
                .read_exact_at(&mut buffer[..block.len()], (index * BLOCK) as u64)
                .map_err(|_| Error::Io)?;
            if &buffer[..block.len()] != block {
                return Err(Error::Denied);
            }
        }
        live(&mut valid)?;
        if self.check(bytes.len())? != written {
            return Err(Error::Denied);
        }
        // No removal, truncation or recovery on any managed failure. The
        // caller must reconcile delivery rather than reuse a reservation.
        live(&mut valid)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs,
        os::unix::fs::{OpenOptionsExt, PermissionsExt, symlink},
    };

    fn private() -> tempfile::TempDir {
        tempfile::Builder::new()
            .permissions(fs::Permissions::from_mode(0o700))
            .tempdir_in("/private/tmp")
            .unwrap()
    }
    fn digest(bytes: &[u8]) -> [u8; 32] {
        Sha256::digest(bytes).into()
    }

    #[test]
    fn journal_destination_files_exact_bounded_bytes_once() {
        for length in [1, BLOCK + 1, LIMIT] {
            let directory = private();
            let destination = Destination::reserve(directory.path()).unwrap();
            assert_eq!(destination.verify_empty(), Ok(()));
            let bytes = vec![b'x'; length];
            assert_eq!(destination.file(&bytes, digest(&bytes), || true), Ok(()));
            let path = directory.path().join(NAME);
            assert_eq!(fs::read(&path).unwrap(), bytes);
            let metadata = path.metadata().unwrap();
            assert_eq!(metadata.mode() & 0o7777, 0o600);
            assert_eq!(metadata.nlink(), 1);
            assert_eq!(metadata.uid(), geteuid().as_raw());
            assert!(Destination::reserve(directory.path()).is_err());
            assert_eq!(fs::read(path).unwrap(), bytes);
        }
    }

    #[test]
    fn journal_destination_rejects_bad_content_or_expiry_without_removing_reservation() {
        for case in ["empty", "oversized", "digest", "expired", "partial"] {
            let directory = private();
            let destination = Destination::reserve(directory.path()).unwrap();
            let path = directory.path().join(NAME);
            let bytes = vec![
                b'x';
                match case {
                    "empty" => 0,
                    "oversized" => LIMIT + 1,
                    _ => BLOCK + 1,
                }
            ];
            let expected = if case == "digest" {
                [0; 32]
            } else {
                digest(&bytes)
            };
            let result = destination.file(&bytes, expected, || {
                case != "expired" && (case != "partial" || path.metadata().unwrap().len() == 0)
            });
            assert!(result.is_err());
            let retained = fs::read(path).unwrap();
            assert_eq!(retained.len(), if case == "partial" { BLOCK } else { 0 });
            assert!(Destination::reserve(directory.path()).is_err());
        }
    }

    #[test]
    fn journal_destination_rejects_unsafe_paths_and_existing_names() {
        for case in [
            "directory_mode",
            "directory_acl",
            "symlink",
            "ancestor_symlink",
            "existing",
            "leaf_symlink",
        ] {
            let root = private();
            let path = root.path().join("destination");
            fs::create_dir(&path).unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
            let selected = match case {
                "directory_mode" => {
                    fs::set_permissions(&path, fs::Permissions::from_mode(0o750)).unwrap();
                    path.clone()
                }
                "directory_acl" => {
                    exacl::setfacl(
                        &[&path],
                        &[exacl::AclEntry::allow_user(
                            &geteuid().as_raw().to_string(),
                            exacl::Perm::READ,
                            None,
                        )],
                        Some(exacl::AclOption::SYMLINK_ACL),
                    )
                    .unwrap();
                    path.clone()
                }
                "symlink" => {
                    symlink(&path, root.path().join("alias")).unwrap();
                    root.path().join("alias")
                }
                "ancestor_symlink" => {
                    symlink(root.path(), root.path().join("alias")).unwrap();
                    root.path().join("alias/destination")
                }
                "existing" => {
                    fs::write(path.join(NAME), b"retained").unwrap();
                    path.clone()
                }
                "leaf_symlink" => {
                    fs::write(root.path().join("retained"), b"retained").unwrap();
                    symlink(root.path().join("retained"), path.join(NAME)).unwrap();
                    path.clone()
                }
                _ => unreachable!(),
            };
            assert!(Destination::reserve(&selected).is_err());
            if matches!(case, "existing" | "leaf_symlink") {
                assert_eq!(fs::read(path.join(NAME)).unwrap(), b"retained");
            }
        }
    }

    #[test]
    fn journal_destination_detects_metadata_name_and_directory_substitution() {
        for case in ["write", "mode", "link", "inode", "directory", "acl"] {
            let root = private();
            let path = root.path().join("destination");
            fs::create_dir(&path).unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
            let destination = Destination::reserve(&path).unwrap();
            let leaf = path.join(NAME);
            match case {
                "write" => fs::write(&leaf, b"changed").unwrap(),
                "mode" => fs::set_permissions(&leaf, fs::Permissions::from_mode(0o640)).unwrap(),
                "link" => fs::hard_link(&leaf, root.path().join("retained")).unwrap(),
                "inode" => {
                    fs::rename(&leaf, root.path().join("retained")).unwrap();
                    drop(
                        fs::OpenOptions::new()
                            .write(true)
                            .create_new(true)
                            .mode(0o600)
                            .open(&leaf)
                            .unwrap(),
                    );
                }
                "directory" => {
                    fs::rename(&path, root.path().join("retained")).unwrap();
                    fs::create_dir(&path).unwrap();
                    fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
                }
                "acl" => exacl::setfacl(
                    &[&leaf],
                    &[exacl::AclEntry::allow_user(
                        &geteuid().as_raw().to_string(),
                        exacl::Perm::READ,
                        None,
                    )],
                    Some(exacl::AclOption::SYMLINK_ACL),
                )
                .unwrap(),
                _ => unreachable!(),
            }
            assert!(destination.verify_empty().is_err());
        }
    }

    #[test]
    fn journal_destination_detects_same_size_tamper_during_filing() {
        let directory = private();
        let destination = Destination::reserve(directory.path()).unwrap();
        let path = directory.path().join(NAME);
        let bytes = vec![b'x'; BLOCK + 1];
        let mut changed = false;
        assert!(
            destination
                .file(&bytes, digest(&bytes), || {
                    if !changed && path.metadata().unwrap().len() > 0 {
                        changed = true;
                        let mut bytes = fs::read(&path).unwrap();
                        bytes[0] ^= 1;
                        fs::write(&path, bytes).unwrap();
                    }
                    true
                })
                .is_err()
        );
        assert!(changed);
        assert_eq!(fs::read(path).unwrap()[0], b'x' ^ 1);
    }
}
