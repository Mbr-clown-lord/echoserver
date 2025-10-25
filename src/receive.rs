use windows::Win32::Networking::WinSock::{SEND_RECV_FLAGS, SOCKET, SOCKET_ERROR, recv};
use crate::apperror::AppError;


pub type Result<T> = std::result::Result<T, AppError>;

pub fn receive_tcp(tcp_socket: SOCKET) -> Result<Vec<u8>> {
    let mut data: Option<Vec<u8>> = None;
    let mut received: usize = 0;
    let mut total_len: usize = 0;

    loop {
        let mut header = [0u8; 12];

        if header.len() < 12 {
            return Err(AppError::InvalidHeader);
        }

        unsafe {
            let ret1 = recv(tcp_socket, &mut header, SEND_RECV_FLAGS(0));
            if ret1 == SOCKET_ERROR {
                return Err(AppError::Io(std::io::Error::last_os_error().into()));
            } else if ret1 == 0 {
                return Err(AppError::Disconnected);
            }
        }

        let total = u32::from_be_bytes(header[0..4].try_into().unwrap()) as usize;
        let offset = u32::from_be_bytes(header[4..8].try_into().unwrap()) as usize;
        let chunk_size = u32::from_be_bytes(header[8..12].try_into().unwrap()) as usize;

        if data.is_none() {
            data = Some(vec![0u8; total]);
            total_len = total;
        }

        let buffer = data.as_mut().unwrap();

        let mut chunk_data = vec![0u8; chunk_size];

        unsafe {
            let ret2 = recv(tcp_socket, &mut chunk_data, SEND_RECV_FLAGS(0));
            if ret2 == SOCKET_ERROR {
                return Err(AppError::Io(std::io::Error::last_os_error().into()));
            } else if ret2 == 0 {
                return Err(AppError::Disconnected);
            }
        }

        buffer[offset..(offset + chunk_size)].copy_from_slice(&chunk_data);
        received += chunk_size;
        if received >= total_len {
            break;
        }
    }
    Ok(data.unwrap_or_default())
}
