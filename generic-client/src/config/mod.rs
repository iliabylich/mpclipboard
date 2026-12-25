#[cfg(any(target_os = "linux", target_os = "macos"))]
mod file;
#[cfg(target_os = "android")]
mod inline;

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub use file::{ConfigError, ConfigIdError, ConfigTokenError, ConfigUrlError, LookupError};
#[cfg(target_os = "android")]
pub use inline::ConfigError;

use crate::url::Url;
use mpclipboard_shared::{ID, Token};

#[derive(Debug, Clone)]
pub(crate) struct Config {
    pub(crate) url: Url,
    pub(crate) token: Token,
    pub(crate) id: ID,
}
