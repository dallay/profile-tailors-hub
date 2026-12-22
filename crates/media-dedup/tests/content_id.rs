use media_dedup::{ContentId, ContentIdError};
use std::io::{self, Cursor, Read};

struct FailingReader;

impl Read for FailingReader {
    fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
        Err(io::Error::new(io::ErrorKind::PermissionDenied, "fixture read failure"))
    }
}

#[test]
fn content_id_exposes_scope_digest_and_size() {
    let bytes = vec![42; 65_536];
    let identity = ContentId::read(uuid::Uuid::from_u128(7), bytes.as_slice(), 65_536).unwrap();

    assert_eq!(identity.workspace_id(), uuid::Uuid::from_u128(7));
    assert_eq!(identity.digest(), blake3::hash(&bytes).to_hex().as_str());
    assert_eq!(identity.size_bytes(), bytes.len() as u64);
    assert_eq!(
        identity,
        ContentId::read(uuid::Uuid::from_u128(7), Cursor::new(bytes), 65_536).unwrap()
    );
}

#[test]
fn content_id_reports_the_limit_when_input_is_too_large() {
    let result = ContentId::read(uuid::Uuid::from_u128(7), &b"four"[..], 3);

    assert!(matches!(result, Err(ContentIdError::TooLarge { limit: 3 })));
}

#[test]
fn content_id_preserves_reader_errors_as_sources() {
    let error = ContentId::read(uuid::Uuid::from_u128(7), FailingReader, 3).unwrap_err();

    match &error {
        ContentIdError::Io(source) => assert_eq!(source.kind(), io::ErrorKind::PermissionDenied),
        ContentIdError::TooLarge { .. } => panic!("reader errors are not size errors"),
    }
    assert!(std::error::Error::source(&error).is_some());
}
