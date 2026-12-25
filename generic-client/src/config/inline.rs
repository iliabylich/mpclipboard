use crate::{
    config::Config,
    url::{Url, UrlParseError},
};
use mpclipboard_shared::{FixedStrError, ID, Token};

impl Config {
    pub(crate) fn new_inline(url: &str, token: &str, id: &str) -> Result<Self, ConfigError> {
        let url = Url::parse(url)?;
        let token = Token::new(token).map_err(ConfigError::Token)?;
        let id = ID::new(id).map_err(ConfigError::Id)?;
        Ok(Self { url, token, id })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ConfigError {
    #[error("invalid url: {0}")]
    Url(#[from] UrlParseError),
    #[error("invalid token: {0}")]
    Token(FixedStrError),
    #[error("invalid id: {0}")]
    Id(FixedStrError),
}
