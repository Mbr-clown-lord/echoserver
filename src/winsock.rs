use windows::Win32::Networking::WinSock::{
    AF_INET, INVALID_SOCKET, IPPROTO_TCP, IPPROTO_UDP, SOCK_DGRAM, SOCK_STREAM, SOCKET, WSACleanup,
    WSADATA, WSAStartup, socket,
};
use crate::apperror::AppError;  

pub type Result<T> = std::result::Result<T, AppError>;

pub fn make_word(low: u8, high: u8) -> u16 {
    (low as u16) | ((high as u16) << 8)
}

pub fn init_winsock() -> Result<WSADATA> {
    unsafe {
        let mut wsa_data = WSADATA::default();
        let ret = WSAStartup(make_word(2, 2), &mut wsa_data);
        if ret != 0 {
            return Err(AppError::WinsockStartup(ret));
        }
        Ok(wsa_data)
    }
}

pub fn cleanup_winsock() -> Result<()> {
    unsafe {
        let ret = WSACleanup();
        if ret != 0 {
            return Err(std::io::Error::last_os_error().into());
        }
        Ok(())
    }
}

pub fn create_stcp() -> Result<SOCKET> {
    unsafe {
        let tcp_socket = socket(AF_INET.0.into(), SOCK_STREAM, IPPROTO_TCP.0)?;
        if tcp_socket == INVALID_SOCKET {
            return Err(AppError::Io(std::io::Error::last_os_error()));
        }
        Ok(tcp_socket)
    }
}

pub fn create_sudp() -> Result<SOCKET> {
    unsafe {
        let tcp_socket = socket(AF_INET.0.into(), SOCK_DGRAM, IPPROTO_UDP.0)?;
        if tcp_socket == INVALID_SOCKET {
            return Err(AppError::Io(std::io::Error::last_os_error()));
        }
        Ok(tcp_socket)
    }
}
