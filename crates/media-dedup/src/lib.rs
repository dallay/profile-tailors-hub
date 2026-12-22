//! Exact whole-file identities, independent of HTTP and persistence.
use std::{
    error::Error,
    fmt,
    io::{self, Read},
};

mod local_cas;

pub use local_cas::{CasError, LocalCas};

#[derive(Debug)]
pub enum ContentIdError {
    TooLarge { limit: u64 },
    Io(io::Error),
}

impl fmt::Display for ContentIdError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLarge { limit } => write!(formatter, "file exceeds limit of {limit} bytes"),
            Self::Io(error) => error.fmt(formatter),
        }
    }
}

impl Error for ContentIdError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::TooLarge { .. } => None,
            Self::Io(error) => Some(error),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContentId {
    workspace: uuid::Uuid,
    digest: String,
    size: u64,
}

impl ContentId {
    pub fn workspace_id(&self) -> uuid::Uuid {
        self.workspace
    }

    pub fn digest(&self) -> &str {
        &self.digest
    }

    pub fn size_bytes(&self) -> u64 {
        self.size
    }

    pub fn read(workspace: uuid::Uuid, mut source: impl Read, limit: u64) -> Result<Self, ContentIdError> {
        let (hash, size) = hash_stream(&mut source, limit, |_| Ok(())).map_err(|error| match error {
            StreamError::TooLarge { limit } => ContentIdError::TooLarge { limit },
            StreamError::Read(error) | StreamError::Write(error) => ContentIdError::Io(error),
        })?;
        Ok(Self {
            workspace,
            digest: hash.finalize().to_hex().to_string(),
            size,
        })
    }
}

enum StreamError {
    TooLarge { limit: u64 },
    Read(io::Error),
    Write(io::Error),
}

fn hash_stream(
    mut source: impl Read,
    limit: u64,
    mut write_chunk: impl FnMut(&[u8]) -> io::Result<()>,
) -> Result<(blake3::Hasher, u64), StreamError> {
    let mut hash = blake3::Hasher::new();
    let mut buffer = [0; 16384];
    let mut size = 0u64;

    loop {
        let count = match source.read(&mut buffer) {
            Ok(0) => break,
            Ok(count) => count,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(StreamError::Read(error)),
        };
        let count = count as u64;
        if count > limit - size {
            return Err(StreamError::TooLarge { limit });
        }
        let chunk = &buffer[..count as usize];
        write_chunk(chunk).map_err(StreamError::Write)?;
        hash.update(chunk);
        size += count;
    }

    Ok((hash, size))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_bytes_and_scope_define_identity() {
        let id = |w, bytes: &[u8]| ContentId::read(w, bytes, 65536).unwrap();
        let file = vec![42; 65536];
        let a = id(uuid::Uuid::from_u128(7), &file);
        assert_eq!(a.digest(), blake3::hash(&file).to_hex().as_str());
        assert_eq!(a, id(uuid::Uuid::from_u128(7), &file));
        assert_ne!(a, id(uuid::Uuid::from_u128(8), &file));
        assert_ne!(a, id(uuid::Uuid::from_u128(7), &file[..65535]));
        assert!(ContentId::read(uuid::Uuid::from_u128(7), &file[..], 65535).is_err());
    }
}
