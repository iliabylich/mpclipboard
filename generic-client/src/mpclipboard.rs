#[cfg(any(target_os = "linux", target_os = "macos"))]
use crate::tls_config::native_roots;
use crate::{
    Output,
    config::{Config, ConfigError},
    logger::Logger,
    runtime::{Runtime, RuntimeError},
    tls_config::{TlsConfigError, tls_config},
};
use mpclipboard_shared::{Message, Store};
use rustix::fd::{AsFd, BorrowedFd};

pub struct MPClipboard {
    runtime: Runtime,
    store: Store,
}

impl MPClipboard {
    fn new(
        config: Config,
        roots: impl IntoIterator<Item = impl AsRef<[u8]>>,
    ) -> Result<Self, MPClipboardError> {
        log::info!("Running with config {config:?}");
        let tls_config = tls_config(roots)?;
        let runtime = Runtime::new(config, tls_config)?;

        Ok(Self {
            runtime,
            store: Store::default(),
        })
    }

    #[cfg(target_os = "android")]
    pub fn new_inline_with_roots(
        url: &str,
        token: &str,
        id: &str,
        roots: impl IntoIterator<Item = impl AsRef<[u8]>>,
    ) -> Result<Self, MPClipboardError> {
        Logger::init();
        let config = Config::new_inline(url, token, id)?;
        Self::new(config, roots)
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    pub fn new_from_file() -> Result<Self, MPClipboardError> {
        Logger::init();
        let config = Config::new_from_file()?;
        Self::new(config, native_roots())
    }

    pub fn read(&mut self) -> Result<Output, MPClipboardError> {
        let (connectivity, received) = self.runtime.drain()?;

        let text = match received {
            Some(message) if self.store.add(message) => Some(message),
            _ => None,
        };

        Ok(Output { connectivity, text })
    }

    pub fn push_text(&mut self, text: &str) -> Result<bool, MPClipboardError> {
        let Some(message) = Message::truncate(text) else {
            log::info!("Skipping empty text");
            return Ok(false);
        };

        if !self.store.add(message) {
            return Ok(false);
        }

        self.runtime.push(message)?;
        Ok(true)
    }
}

impl AsFd for MPClipboard {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.runtime.as_fd()
    }
}

#[derive(Debug, thiserror::Error)]
pub enum MPClipboardError {
    #[error("config error: {0}")]
    Config(#[from] ConfigError),
    #[error("TLS config error: {0}")]
    TlsConfig(#[from] TlsConfigError),
    #[error("runtime error: {0}")]
    Runtime(#[from] RuntimeError),
}
