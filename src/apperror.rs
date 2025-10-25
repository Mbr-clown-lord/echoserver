use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Winsock init failed with code: {0}")]
    WinsockStartup(i32),

    #[error("Windows API error: {0}")]
    Windows(#[from] windows_core::Error),

    #[error("Header buffer too small")]
    InvalidHeader,

    #[error("Client Disconnected")]
    Disconnected,
}