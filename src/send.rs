use windows::Win32::Networking::WinSock::{SEND_RECV_FLAGS, SOCKET, SOCKET_ERROR, send};
use crate::apperror::AppError;

pub type Result<T> = std::result::Result<T, AppError>;

pub fn send_tcp(tcp_socket: SOCKET, msg: &str) -> Result<()> {
    let data = msg.as_bytes();
    let total_len = data.len() as u32;
    let mut offset = 0u32;

    while offset < total_len {
        let chunk_size = std::cmp::min(1012, (total_len - offset) as usize) as u32;

        let mut header = Vec::new();
        header.extend_from_slice(&total_len.to_be_bytes());
        header.extend_from_slice(&offset.to_be_bytes());
        header.extend_from_slice(&chunk_size.to_be_bytes());

        let chunk_data = &data[offset as usize..(offset + chunk_size) as usize];
        unsafe {
            let ret1 = send(tcp_socket, &header, SEND_RECV_FLAGS(0));
            if ret1 == SOCKET_ERROR {
                return Err(AppError::Io(std::io::Error::last_os_error().into()));
            }
            let ret2 = send(tcp_socket, &chunk_data, SEND_RECV_FLAGS(0));
            if ret2 == SOCKET_ERROR {
                return Err(AppError::Io(std::io::Error::last_os_error().into()));
            }
        }
        offset += chunk_size;
    }
    Ok(())
}
