use crate::receive::receive_tcp;
use crate::send::send_tcp;
use crate::winsock::{cleanup_winsock, create_stcp, init_winsock};
use std::mem::size_of;
use std::sync::{Arc, Mutex};
use std::thread;
use windows::Win32::Networking::WinSock::{
    AF_INET, IN_ADDR, IN_ADDR_0, INADDR_ANY, INVALID_SOCKET, SOCKADDR, SOCKADDR_IN, SOCKET,
    SOCKET_ERROR, SOMAXCONN, accept, bind, closesocket, listen,
};
use crate::apperror::AppError;
use winsafe::OutputDebugString;

pub type Result<T> = std::result::Result<T, AppError>;

pub fn run_server(running: Arc<Mutex<bool>>) {
    if let Ok(_wsa_data) = init_winsock() {
        if let Ok(tcp_socket) = create_stcp() {
            let port: u16 = 9999;

            if let Err(e) = bind_socket(tcp_socket, port) {
                eprintln!("Bind socket failed with code: {}", e);
            }

            if let Err(e) = listen_client(tcp_socket) {
                eprintln!("Listen client failed with code: {}", e);
            }

            eprintln!("[Server] Waiting for client...");
            OutputDebugString("[EchoService] Server is running.\0");

            while *running.lock().unwrap() {
                match accept_client(tcp_socket) {
                    Ok(client_socket) => {
                        eprintln!("Client connected.");
                        OutputDebugString("[EchoService] Client connected.\0");
                        thread::spawn(move || client_thread(client_socket));
                    }
                    Err(e) => {
                        eprintln!("Client connect failed with code: {}", e);
                        OutputDebugString("[EchoService] Client connect failed.\0");
                        break;
                    }
                }
            }

            OutputDebugString("[EchoService] Server is shutting down.\0");

            unsafe {
                closesocket(tcp_socket);
            }

            if let Err(e) = cleanup_winsock() {
                eprintln!("Cleanup winsock from server failed with code: {}", e);
            }
        }
    }
}

fn client_thread(client_socket: SOCKET) -> Result<()> {
    loop {
        match receive_tcp(client_socket) {
            Ok(msg) => {
                let msg = std::str::from_utf8(&msg).expect("Parse to UTF-8 failed");

                if let Err(e) = send_tcp(client_socket, msg) {
                    eprintln!("Send from client failed with code: {}", e);
                    break;
                }
            }
            Err(e) => {
                eprintln!("Receive from client failed with code: {}", e);
                break;
            }
        }
    }

    unsafe {
        closesocket(client_socket);
    }
    
    OutputDebugString("[EchoService] Client disconnected.\0");

    Ok(())
}


fn bind_socket(socket: SOCKET, port: u16) -> Result<()> {
    let server_addr = SOCKADDR_IN {
        sin_family: AF_INET,
        sin_port: port.to_be(),
        sin_addr: IN_ADDR {
            S_un: IN_ADDR_0 { S_addr: INADDR_ANY },
        },
        sin_zero: [0; 8],
    };

    let ret = unsafe {
        bind(
            socket,
            &server_addr as *const SOCKADDR_IN as *const SOCKADDR,
            size_of::<SOCKADDR_IN>() as i32,
        )
    };

    if ret == SOCKET_ERROR {
        return Err(AppError::Io(std::io::Error::last_os_error().into()));
    }
    Ok(())
}

fn listen_client(tcp_socket: SOCKET) -> Result<()> {
    unsafe {
        let ret = listen(tcp_socket, SOMAXCONN as i32);
        if ret == SOCKET_ERROR {
            return Err(AppError::Io(std::io::Error::last_os_error().into()));
        }
        Ok(())
    }
}

fn accept_client(tcp_socket: SOCKET) -> Result<SOCKET> {
    unsafe {
        let mut client_addr = SOCKADDR_IN::default();
        let mut addr_len = size_of::<SOCKADDR_IN>() as i32;

        let client_socket = accept(
            tcp_socket,
            Some(&mut client_addr as *mut SOCKADDR_IN as *mut SOCKADDR),
            Some(&mut addr_len),
        )?;

        if client_socket == INVALID_SOCKET {
            return Err(AppError::Io(std::io::Error::last_os_error().into()));
        }
        Ok(client_socket)
    }
}