use super::{ContentId, StreamError, hash_stream};
use std::{
    error::Error,
    fmt,
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

static TEMP_FILE_SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[derive(Debug)]
pub enum CasError {
    TooLarge { limit: u64 },
    Read(io::Error),
    Storage(io::Error),
}

impl fmt::Display for CasError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLarge { limit } => write!(formatter, "file exceeds limit of {limit} bytes"),
            Self::Read(error) => write!(formatter, "failed to read content: {error}"),
            Self::Storage(error) => write!(formatter, "local CAS storage error: {error}"),
        }
    }
}

impl Error for CasError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::TooLarge { .. } => None,
            Self::Read(error) | Self::Storage(error) => Some(error),
        }
    }
}

impl From<StreamError> for CasError {
    fn from(error: StreamError) -> Self {
        match error {
            StreamError::TooLarge { limit } => Self::TooLarge { limit },
            StreamError::Read(error) => Self::Read(error),
            StreamError::Write(error) => Self::Storage(error),
        }
    }
}

/// A whole-file content-addressable store scoped to workspace directories.
pub struct LocalCas {
    root: PathBuf,
}

impl LocalCas {
    /// Create a CAS that stores each blob below `root/<workspace>/<digest>`.
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// Stream content into the CAS and return its workspace-scoped identity.
    pub fn store(&self, workspace: uuid::Uuid, source: impl Read, limit: u64) -> Result<ContentId, CasError> {
        let directory = self.root.join(workspace.to_string());
        fs::create_dir_all(&directory).map_err(CasError::Storage)?;

        let mut temporary = TemporaryBlob::create(&directory).map_err(CasError::Storage)?;
        let (hash, size) = hash_stream(source, limit, |chunk| temporary.write_chunk(chunk))?;
        temporary.finish().map_err(CasError::Storage)?;

        let identity = ContentId {
            workspace,
            digest: hash.finalize().to_hex().to_string(),
            size,
        };
        let destination = self.blob_path(&identity);
        match fs::hard_link(&temporary.path, &destination) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                drop(self.open(&identity)?);
            }
            Err(error) => return Err(CasError::Storage(error)),
        }

        Ok(identity)
    }

    /// Open a stored blob after checking that its file size matches the identity.
    pub fn open(&self, identity: &ContentId) -> Result<File, CasError> {
        let file = File::open(self.blob_path(identity)).map_err(CasError::Storage)?;
        let metadata = file.metadata().map_err(CasError::Storage)?;
        if !metadata.is_file() || metadata.len() != identity.size {
            return Err(CasError::Storage(io::Error::new(
                io::ErrorKind::InvalidData,
                "CAS blob does not match its content identity",
            )));
        }
        Ok(file)
    }

    fn blob_path(&self, identity: &ContentId) -> PathBuf {
        self.root.join(identity.workspace.to_string()).join(&identity.digest)
    }
}

struct TemporaryBlob {
    path: PathBuf,
    file: Option<File>,
}

impl TemporaryBlob {
    fn create(directory: &Path) -> io::Result<Self> {
        for _ in 0..128 {
            let sequence = TEMP_FILE_SEQUENCE.fetch_add(1, Ordering::Relaxed);
            let path = directory.join(format!(".media-dedup-{}-{sequence}.tmp", std::process::id()));
            match OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(file) => return Ok(Self { path, file: Some(file) }),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error),
            }
        }
        Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "could not allocate a unique temporary CAS file",
        ))
    }

    fn write_chunk(&mut self, chunk: &[u8]) -> io::Result<()> {
        match self.file.as_mut() {
            Some(file) => file.write_all(chunk),
            None => Err(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "temporary CAS file is closed",
            )),
        }
    }

    fn finish(&mut self) -> io::Result<()> {
        if let Some(file) = self.file.as_mut() {
            file.flush()?;
            file.sync_all()?;
        }
        self.file.take();
        Ok(())
    }
}

impl Drop for TemporaryBlob {
    fn drop(&mut self) {
        drop(self.file.take());
        let _ = fs::remove_file(&self.path);
    }
}
