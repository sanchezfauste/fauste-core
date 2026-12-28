use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;
use serde::de::DeserializeOwned;

/// Nothing larger is written or read: 64 MiB, days of sound.
const MOST: u64 = 64 * 1024 * 1024;

/// A file as it is now, and what was asked of it. A file that changes its
/// size or its time has another key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Key(String);

/// What is known of files, one entry for each [`Key`], in a folder. It may be
/// deleted at any moment: nothing but time is lost.
#[derive(Debug)]
pub struct Cache {
    folder: PathBuf,
    version: u32,
    written: AtomicU64,
}

/// FNV-1a: always the same, unlike the one of the standard library.
fn hash(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

impl Cache {
    /// It does not touch the disk. `version`: to be raised when what is kept
    /// changes, or how it is found out.
    pub fn new(folder: PathBuf, version: u32) -> Self {
        Self {
            folder,
            version,
            written: AtomicU64::new(0),
        }
    }

    /// `asked`: what else changes the answer, such as the settings. `None`:
    /// the file cannot be looked at.
    pub fn key(&self, file: &Path, asked: &str) -> Option<Key> {
        let file = file.canonicalize().ok()?;
        let about = fs::metadata(&file).ok()?;
        let time = about.modified().ok()?;
        let time = match time.duration_since(UNIX_EPOCH) {
            Ok(after) => after.as_nanos().to_string(),
            Err(before) => format!("-{}", before.duration().as_nanos()),
        };
        let name = file.as_os_str().as_encoded_bytes();
        // Two names that are not text must not become the same one.
        let name: String = name.iter().map(|byte| format!("{byte:02x}")).collect();
        let version = self.version;
        let size = about.len();
        Some(Key(format!("{version}|{name}|{size}|{time}|{asked}")))
    }

    fn prefix(&self) -> String {
        format!("v{}-", self.version)
    }

    fn place(&self, key: &Key) -> PathBuf {
        let name = format!("{}{:016x}.bin", self.prefix(), hash(&key.0));
        self.folder.join(name)
    }

    /// What was kept. One that is damaged is deleted.
    pub fn load<T: DeserializeOwned>(&self, key: &Key) -> Option<T> {
        let place = self.place(key);
        if fs::metadata(&place).ok()?.len() > MOST {
            let _ = fs::remove_file(&place);
            return None;
        }
        let bytes = fs::read(&place).ok()?;
        match postcard::from_bytes::<(String, T)>(&bytes) {
            Ok((of, value)) => {
                // Another file with the same hash.
                if of != key.0 {
                    return None;
                }
                // `sweep` deletes first what was not used for longer.
                if let Ok(file) = File::options().append(true).open(&place) {
                    let _ = file.set_modified(SystemTime::now());
                }
                Some(value)
            }
            Err(_) => {
                let _ = fs::remove_file(&place);
                None
            }
        }
    }

    /// It is written whole or not at all.
    pub fn store<T: Serialize>(&self, key: &Key, value: &T) -> io::Result<()> {
        let bytes = postcard::to_allocvec(&(&key.0, value)).map_err(io::Error::other)?;
        if bytes.len() as u64 > MOST {
            return Err(io::Error::other("too large to be kept"));
        }
        fs::create_dir_all(&self.folder)?;
        let place = self.place(key);
        let n = self.written.fetch_add(1, Ordering::Relaxed);
        let new = place.with_extension(format!("{}-{n}.tmp", std::process::id()));
        let write = || {
            let mut file = File::create(&new)?;
            file.write_all(&bytes)?;
            drop(file);
            fs::rename(&new, &place)
        };
        write().inspect_err(|_| {
            let _ = fs::remove_file(&new);
        })
    }

    /// Deletes what is of no use: the entries of other versions, what was
    /// left half written, and those that were not used for longer until the
    /// rest takes `most_bytes`. Nothing else in the folder is touched. To be
    /// called before anything is stored, away from who waits.
    pub fn sweep(&self, most_bytes: u64) {
        let Ok(entries) = fs::read_dir(&self.folder) else {
            return;
        };
        let current = self.prefix();
        let mut kept = Vec::new();
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name();
            let Some(name) = name.to_str().filter(|name| is_own(name)) else {
                continue;
            };
            if name.ends_with(".tmp") || !name.starts_with(&current) {
                let _ = fs::remove_file(path);
            } else if let Ok(about) = entry.metadata() {
                let used = about.modified().unwrap_or(UNIX_EPOCH);
                kept.push((used, about.len(), path));
            }
        }
        kept.sort_by_key(|(used, ..)| std::cmp::Reverse(*used));
        let mut total = 0_u64;
        for (_, bytes, path) in kept {
            total = total.saturating_add(bytes);
            if total > most_bytes {
                let _ = fs::remove_file(path);
            }
        }
    }
}

/// Whether a name is one of those that a cache writes: `v1-<16 digits>.`.
fn is_own(name: &str) -> bool {
    let rest = name.strip_prefix('v').and_then(|name| name.split_once('-'));
    rest.is_some_and(|(version, rest)| {
        let (hash, end) = rest.split_once('.').unwrap_or_default();
        !version.is_empty()
            && version.bytes().all(|byte| byte.is_ascii_digit())
            && hash.len() == 16
            && hash.bytes().all(|byte| byte.is_ascii_hexdigit())
            && (end == "bin" || end.ends_with(".tmp"))
    })
}
