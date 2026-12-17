use media_dedup::{CasError, ContentId, LocalCas};
use std::{
    fs,
    io::{self, Cursor, Read},
    path::PathBuf,
    sync::{
        Arc, Barrier,
        atomic::{AtomicU64, Ordering},
    },
};

struct TestDir(PathBuf);

impl TestDir {
    fn new() -> Self {
        static NEXT_ID: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "media-dedup-test-{}-{}",
            std::process::id(),
            NEXT_ID.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

struct FailsAfterBytes(bool);

impl Read for FailsAfterBytes {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        if self.0 {
            return Err(io::Error::new(io::ErrorKind::PermissionDenied, "fixture read failure"));
        }
        self.0 = true;
        buffer[..4].copy_from_slice(b"part");
        Ok(4)
    }
}

fn read_blob(cas: &LocalCas, identity: &ContentId) -> Vec<u8> {
    let mut file = cas.open(identity).unwrap();
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).unwrap();
    bytes
}

#[test]
fn local_cas_streams_blobs_and_keeps_workspaces_isolated() {
    let directory = TestDir::new();
    let cas = LocalCas::new(&directory.0);
    let bytes = b"shared media bytes".to_vec();

    let first = cas.store(7, Cursor::new(bytes.clone()), 1024).unwrap();
    let second_workspace = ContentId::read(8, bytes.as_slice(), 1024).unwrap();

    assert_eq!(first.workspace_id(), 7);
    assert_eq!(first.digest(), blake3::hash(&bytes).to_hex().as_str());
    assert_eq!(first.size_bytes(), bytes.len() as u64);
    assert_eq!(read_blob(&cas, &first), bytes);
    assert!(matches!(
        cas.open(&second_workspace),
        Err(CasError::Storage(error)) if error.kind() == io::ErrorKind::NotFound
    ));

    let second = cas.store(8, Cursor::new(bytes.clone()), 1024).unwrap();
    assert_ne!(first, second);
    assert_eq!(read_blob(&cas, &second), bytes);
}

#[test]
fn local_cas_reuses_the_same_blob_for_repeated_writes() {
    let directory = TestDir::new();
    let cas = LocalCas::new(&directory.0);
    let bytes = b"one physical blob";

    let first = cas.store(7, bytes.as_slice(), 1024).unwrap();
    let second = cas.store(7, bytes.as_slice(), 1024).unwrap();

    assert_eq!(first, second);
    assert_eq!(fs::read_dir(directory.0.join("7")).unwrap().count(), 1);
    assert_eq!(read_blob(&cas, &first), bytes);
}

#[test]
fn local_cas_concurrent_duplicate_writes_publish_one_complete_blob() {
    let directory = TestDir::new();
    let cas = Arc::new(LocalCas::new(&directory.0));
    let bytes = vec![42; 256 * 1024];
    let barrier = Arc::new(Barrier::new(4));

    let writers: Vec<_> = (0..4)
        .map(|_| {
            let cas = Arc::clone(&cas);
            let barrier = Arc::clone(&barrier);
            let bytes = bytes.clone();
            std::thread::spawn(move || {
                barrier.wait();
                cas.store(7, Cursor::new(bytes), 512 * 1024).unwrap()
            })
        })
        .collect();

    let identities: Vec<_> = writers.into_iter().map(|writer| writer.join().unwrap()).collect();

    assert!(identities.iter().all(|identity| identity == &identities[0]));
    assert_eq!(fs::read_dir(directory.0.join("7")).unwrap().count(), 1);
    assert_eq!(read_blob(&cas, &identities[0]), bytes);
}

#[test]
fn local_cas_rejects_oversized_content_without_publishing_a_blob() {
    let directory = TestDir::new();
    let cas = LocalCas::new(&directory.0);

    let error = cas.store(7, &b"four"[..], 3).unwrap_err();

    assert!(matches!(error, CasError::TooLarge { limit: 3 }));
    assert_eq!(fs::read_dir(directory.0.join("7")).unwrap().count(), 0);
}

#[test]
fn local_cas_preserves_reader_errors_and_removes_partial_files() {
    let directory = TestDir::new();
    let cas = LocalCas::new(&directory.0);

    let error = cas.store(7, FailsAfterBytes(false), 1024).unwrap_err();

    match &error {
        CasError::Read(source) => assert_eq!(source.kind(), io::ErrorKind::PermissionDenied),
        CasError::TooLarge { .. } | CasError::Storage(_) => {
            panic!("source failures must remain read errors")
        }
    }
    assert!(std::error::Error::source(&error).is_some());
    assert_eq!(fs::read_dir(directory.0.join("7")).unwrap().count(), 0);
}

#[test]
fn local_cas_reports_filesystem_failures_as_storage_errors() {
    let directory = TestDir::new();
    let invalid_root = directory.0.join("not-a-directory");
    fs::write(&invalid_root, b"file").unwrap();
    let cas = LocalCas::new(invalid_root);

    let error = cas.store(7, &b"content"[..], 1024).unwrap_err();

    match &error {
        CasError::Storage(_) => {}
        CasError::TooLarge { .. } | CasError::Read(_) => {
            panic!("filesystem failures must remain storage errors")
        }
    }
    assert!(std::error::Error::source(&error).is_some());
}

#[test]
fn local_cas_does_not_reuse_a_corrupted_blob_of_the_same_size() {
    let directory = TestDir::new();
    let cas = LocalCas::new(&directory.0);
    let bytes = b"original media";
    let identity = cas.store(7, bytes.as_slice(), 1024).unwrap();
    let stored = directory.0.join("7").join(identity.digest());

    // Simulate storage corruption independently of the CAS API.
    let mut corrupted = *bytes;
    corrupted[0] ^= 1;
    fs::write(&stored, corrupted).unwrap();

    assert!(matches!(
        cas.store(7, bytes.as_slice(), 1024),
        Err(CasError::Storage(error)) if error.kind() == io::ErrorKind::InvalidData
    ));
    assert_eq!(fs::read(&stored).unwrap(), corrupted);
    assert_eq!(fs::read_dir(directory.0.join("7")).unwrap().count(), 1);
}
