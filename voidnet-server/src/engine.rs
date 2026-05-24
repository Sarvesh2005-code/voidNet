use std::net::{Ipv4Addr, SocketAddrV4};
use socket2::{Socket, Domain, Type, Protocol, SockAddr};
use tokio::sync::mpsc;
use voidnet_core::crypto::Cipher;
use voidnet_core::packet::{create_echo_reply, extract_payload_from_echo_request};
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

pub async fn run(mut tun: tun::AsyncDevice, _bind_ip_str: String, key: [u8; 32]) -> anyhow::Result<()> {
    let raw_socket = Socket::new(Domain::IPV4, Type::RAW, Some(Protocol::ICMPV4))?;
    raw_socket.set_nonblocking(false)?;
    
    let raw_socket_recv = raw_socket.try_clone()?;
    
    let cipher = Arc::new(Cipher::new(&key)?);
    let cipher_clone = cipher.clone();

    let (tx, mut rx) = mpsc::channel::<Vec<u8>>(100);
    
    let client_addr: Arc<Mutex<Option<SockAddr>>> = Arc::new(Mutex::new(None));
    let client_addr_clone = client_addr.clone();

    // Receive thread for ICMP
    std::thread::spawn(move || {
        let mut buf = [std::mem::MaybeUninit::<u8>::uninit(); 65536];
        loop {
            match raw_socket_recv.recv_from(&mut buf) {
                Ok((size, addr)) => {
                    let packet = unsafe { std::slice::from_raw_parts(buf.as_ptr() as *const u8, size) };
                    let payload_opt = extract_payload_from_echo_request(packet).or_else(|| {
                        if size > 20 {
                            extract_payload_from_echo_request(&packet[20..])
                        } else {
                            None
                        }
                    });

                    if let Some((_, payload)) = payload_opt {
                        if let Ok(decrypted) = cipher_clone.decrypt(&payload) {
                            if let Ok(mut c_addr) = client_addr_clone.lock() {
                                *c_addr = Some(addr);
                            }
                            let _ = tx.blocking_send(decrypted);
                        }
                    }
                }
                Err(e) => {
                    tracing::error!("Raw socket recv error: {}", e);
                }
            }
        }
    });

    let mut sequence: u16 = 0;
    let mut tun_buf = [0u8; 65536];

    tracing::info!("Server Engine started. Waiting for VoidNet clients...");

    loop {
        tokio::select! {
            size_res = tun.read(&mut tun_buf) => {
                let size = size_res?;
                let ip_packet = &tun_buf[..size];
                
                match cipher.encrypt(ip_packet) {
                    Ok(encrypted_payload) => {
                        sequence = sequence.wrapping_add(1);
                        let icmp_packet = create_echo_reply(&encrypted_payload, sequence);
                        
                        let target_addr = {
                            let lock = client_addr.lock().unwrap();
                            lock.clone()
                        };
                        
                        if let Some(addr) = target_addr {
                            if let Err(e) = raw_socket.send_to(&icmp_packet, &addr) {
                                tracing::warn!("Failed to send ICMP: {}", e);
                            }
                        }
                    }
                    Err(e) => tracing::error!("Encryption failed: {}", e),
                }
            }
            Some(decrypted_ip_packet) = rx.recv() => {
                if let Err(e) = tun.write_all(&decrypted_ip_packet).await {
                    tracing::error!("Failed to write to TUN: {}", e);
                }
            }
        }
    }
}
