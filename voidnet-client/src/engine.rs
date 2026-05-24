use std::net::{Ipv4Addr, SocketAddrV4};
use socket2::{Socket, Domain, Type, Protocol, SockAddr};
use tokio::sync::mpsc;
use voidnet_core::crypto::Cipher;
use voidnet_core::packet::{create_echo_request, extract_payload_from_echo_reply};
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use rand::Rng;

pub async fn run(mut tun: tun::AsyncDevice, server_ip_str: String, key: [u8; 32], max_jitter: u64, max_padding: usize) -> anyhow::Result<()> {
    let server_ip: Ipv4Addr = server_ip_str.parse()?;
    let server_addr = SockAddr::from(SocketAddrV4::new(server_ip, 0));
    
    let raw_socket = Socket::new(Domain::IPV4, Type::RAW, Some(Protocol::ICMPV4))?;
    raw_socket.set_nonblocking(false)?;
    
    let raw_socket_recv = raw_socket.try_clone()?;
    
    let cipher = Arc::new(Cipher::new(&key)?);
    let cipher_clone = cipher.clone();

    let (tx, mut rx) = mpsc::channel::<Vec<u8>>(100);

    // Receive thread for ICMP
    std::thread::spawn(move || {
        let mut buf = [std::mem::MaybeUninit::<u8>::uninit(); 65536];
        loop {
            match raw_socket_recv.recv_from(&mut buf) {
                Ok((size, _)) => {
                    let packet = unsafe { std::slice::from_raw_parts(buf.as_ptr() as *const u8, size) };
                    // Check both with and without IPv4 header (20 bytes)
                    let payload_opt = extract_payload_from_echo_reply(packet).or_else(|| {
                        if size > 20 {
                            extract_payload_from_echo_reply(&packet[20..])
                        } else {
                            None
                        }
                    });

                    if let Some((_, payload)) = payload_opt {
                        if let Ok(decrypted) = cipher_clone.decrypt(&payload) {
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

    tracing::info!("Client Engine started. Tunneling traffic...");

    loop {
        tokio::select! {
            size_res = tun.read(&mut tun_buf) => {
                let size = size_res?;
                let mut ip_packet = tun_buf[..size].to_vec();
                
                if max_padding > 0 {
                    let mut rng = rand::thread_rng();
                    let pad_len = rng.gen_range(0..=max_padding);
                    let mut pad = vec![0u8; pad_len];
                    rng.fill(&mut pad[..]);
                    ip_packet.extend(pad);
                }

                if max_jitter > 0 {
                    let mut rng = rand::thread_rng();
                    let delay = rng.gen_range(0..=max_jitter);
                    tokio::time::sleep(std::time::Duration::from_millis(delay)).await;
                }
                
                match cipher.encrypt(&ip_packet) {
                    Ok(encrypted_payload) => {
                        sequence = sequence.wrapping_add(1);
                        let icmp_packet = create_echo_request(&encrypted_payload, sequence);
                        
                        if let Err(e) = raw_socket.send_to(&icmp_packet, &server_addr) {
                            tracing::warn!("Failed to send ICMP: {}", e);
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
