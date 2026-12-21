use std::process::ExitCode;

use tokio::task::JoinError;

#[macro_export]
macro_rules! bail {
    ($($arg:tt)*) => {
        return Err($crate::DatashedError::Other(format!($($arg)*)))
    };
}

#[derive(Debug, thiserror::Error)]
pub enum DatashedError {
    #[error(transparent)]
    IO(#[from] std::io::Error),

    #[error(transparent)]
    TomlSer(#[from] toml_edit::ser::Error),

    #[error(transparent)]
    TomlDe(#[from] toml_edit::de::Error),

    #[error(transparent)]
    Polars(#[from] polars::error::PolarsError),

    #[error(transparent)]
    Utf8(#[from] bstr::Utf8Error),

    #[error(transparent)]
    Regex(#[from] regex::Error),

    #[error("{0}")]
    Other(String),
}

impl DatashedError {
    pub fn other<T: Into<String>>(message: T) -> Self {
        Self::Other(message.into())
    }
}

impl From<JoinError> for DatashedError {
    fn from(err: JoinError) -> Self {
        Self::Other(format!("{err}"))
    }
}

pub type DatashedResult<T> = Result<T, DatashedError>;

pub type CommandResult = DatashedResult<ExitCode>;
