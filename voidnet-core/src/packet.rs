// Magic bytes 'V', 'N' to identify VoidNet packets
pub const VOIDNET_MAGIC: u16 = 0x564E;

fn checksum(data: &[u8]) -> u16 {
    let mut sum: u32 = 0;
    let mut i = 0;
    while i < data.len() {
        let word = if i + 1 < data.len() {
            u16::from_be_bytes([data[i], data[i+1]]) as u32
        } else {
            u16::from_be_bytes([data[i], 0]) as u32
        };
        sum = sum.wrapping_add(word);
        i += 2;
    }
    while (sum >> 16) > 0 {
        sum = (sum & 0xffff) + (sum >> 16);
    }
    !(sum as u16)
}

fn create_icmp_packet(icmp_type: u8, payload: &[u8], sequence: u16) -> Vec<u8> {
    let mut packet = vec![0u8; 8 + payload.len()];
    packet[0] = icmp_type; // Type
    packet[1] = 0;         // Code
    // Checksum at 2, 3 (initially 0)
    
    // Identifier
    packet[4..6].copy_from_slice(&VOIDNET_MAGIC.to_be_bytes());
    // Sequence
    packet[6..8].copy_from_slice(&sequence.to_be_bytes());
    
    // Payload
    packet[8..].copy_from_slice(payload);
    
    let csum = checksum(&packet);
    packet[2..4].copy_from_slice(&csum.to_be_bytes());
    
    packet
}

/// Wraps payload into an ICMP Echo Request
pub fn create_echo_request(payload: &[u8], sequence: u16) -> Vec<u8> {
    create_icmp_packet(8, payload, sequence) // Type 8 = Echo Request
}

/// Wraps payload into an ICMP Echo Reply
pub fn create_echo_reply(payload: &[u8], sequence: u16) -> Vec<u8> {
    create_icmp_packet(0, payload, sequence) // Type 0 = Echo Reply
}

pub fn extract_payload_from_echo_request(packet: &[u8]) -> Option<(u16, Vec<u8>)> {
    if packet.len() >= 8 && packet[0] == 8 && packet[1] == 0 {
        let identifier = u16::from_be_bytes([packet[4], packet[5]]);
        if identifier == VOIDNET_MAGIC {
            let sequence = u16::from_be_bytes([packet[6], packet[7]]);
            return Some((sequence, packet[8..].to_vec()));
        }
    }
    None
}

pub fn extract_payload_from_echo_reply(packet: &[u8]) -> Option<(u16, Vec<u8>)> {
    if packet.len() >= 8 && packet[0] == 0 && packet[1] == 0 {
        let identifier = u16::from_be_bytes([packet[4], packet[5]]);
        if identifier == VOIDNET_MAGIC {
            let sequence = u16::from_be_bytes([packet[6], packet[7]]);
            return Some((sequence, packet[8..].to_vec()));
        }
    }
    None
}
