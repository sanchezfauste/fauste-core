use std::fs::{self, File};
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use fc_analysis::Cache;
use tempfile::TempDir;

struct Desk {
    folder: TempDir,
    cache: Cache,
}

impl Desk {
    fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let cache = Cache::new(folder.path().join("cache"), 1);
        Self { folder, cache }
    }

    fn file(&self, name: &str, content: &str) -> PathBuf {
        let file = self.folder.path().join(name);
        fs::write(&file, content).unwrap();
        file
    }

    fn entries(&self) -> Vec<PathBuf> {
        let entries = fs::read_dir(self.folder.path().join("cache"));
        entries
            .into_iter()
            .flatten()
            .map(|e| e.unwrap().path())
            .collect()
    }
}

#[test]
fn what_is_kept_comes_back() {
    let desk = Desk::new();
    let key = desk.cache.key(&desk.file("a", "1"), "").unwrap();
    assert_eq!(desk.cache.load::<Vec<u32>>(&key), None);
    desk.cache.store(&key, &vec![1_u32, 2, 3]).unwrap();
    assert_eq!(desk.cache.load(&key), Some(vec![1_u32, 2, 3]));
}

#[test]
fn another_file_another_question_or_another_version_is_another_key() {
    let desk = Desk::new();
    let (a, b) = (desk.file("a", "1"), desk.file("b", "1"));
    let key = desk.cache.key(&a, "").unwrap();
    assert_eq!(desk.cache.key(&a, "").unwrap(), key);
    assert_ne!(desk.cache.key(&b, "").unwrap(), key);
    assert_ne!(desk.cache.key(&a, "left").unwrap(), key);
    let next = Cache::new(desk.folder.path().join("cache"), 2);
    assert_ne!(next.key(&a, "").unwrap(), key);
    // The same size at another time.
    let open = File::options().append(true).open(&a).unwrap();
    open.set_modified(SystemTime::now() - Duration::from_secs(60))
        .unwrap();
    assert_ne!(desk.cache.key(&a, "").unwrap(), key);
    assert_eq!(desk.cache.key(&desk.folder.path().join("none"), ""), None);
}

#[test]
fn a_damaged_entry_is_deleted() {
    let desk = Desk::new();
    let key = desk.cache.key(&desk.file("a", "1"), "").unwrap();
    desk.cache.store(&key, &vec![1_u32; 100]).unwrap();
    let [entry] = &desk.entries()[..] else {
        unreachable!("one entry");
    };
    fs::write(entry, [255; 20]).unwrap();
    assert_eq!(desk.cache.load::<Vec<u32>>(&key), None);
    assert!(desk.entries().is_empty());
}

#[test]
fn sweeping_deletes_what_is_of_no_use_and_nothing_else() {
    let desk = Desk::new();
    let file = desk.file("a", "1");
    let old = Cache::new(desk.folder.path().join("cache"), 0);
    old.store(&old.key(&file, "").unwrap(), &1_u32).unwrap();
    let key = desk.cache.key(&file, "").unwrap();
    desk.cache.store(&key, &2_u32).unwrap();
    let folder = desk.folder.path().join("cache");
    for name in ["v1-0123456789abcdef.7-1.tmp", "mine.tmp", "v1-notes.bin"] {
        fs::write(folder.join(name), "x").unwrap();
    }
    desk.cache.sweep(u64::MAX);
    assert_eq!(desk.cache.load(&key), Some(2_u32));
    assert_eq!(desk.entries().len(), 3, "{:?}", desk.entries());
    assert!(folder.join("mine.tmp").exists() && folder.join("v1-notes.bin").exists());
}

#[test]
fn sweeping_keeps_what_was_used_last() {
    let desk = Desk::new();
    let keys = ["a", "b", "c"].map(|name| {
        let key = desk.cache.key(&desk.file(name, name), "").unwrap();
        desk.cache.store(&key, &vec![0_u8; 1000]).unwrap();
        key
    });
    for (age, entry) in desk.entries().iter().enumerate() {
        let open = File::options().append(true).open(entry).unwrap();
        let ago = Duration::from_secs(100 + age as u64);
        open.set_modified(SystemTime::now() - ago).unwrap();
    }
    assert!(desk.cache.load::<Vec<u8>>(&keys[1]).is_some());
    desk.cache.sweep(1500);
    let there = keys
        .each_ref()
        .map(|key| desk.cache.load::<Vec<u8>>(key).is_some());
    assert_eq!(there, [false, true, false]);
}

#[test]
fn a_folder_that_is_not_there_is_no_trouble() {
    let desk = Desk::new();
    desk.cache.sweep(0);
    assert!(desk.entries().is_empty());
}
