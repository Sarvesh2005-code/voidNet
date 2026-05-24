pub mod crypto;
pub mod packet;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_crypto_roundtrip() {
        let key = b"01234567890123456789012345678901"; // 32 bytes
        let cipher = crypto::Cipher::new(key).unwrap();
        let msg = b"Hello, VoidNet!";
        let enc = cipher.encrypt(msg).unwrap();
        assert_ne!(msg, enc.as_slice());
        let dec = cipher.decrypt(&enc).unwrap();
        assert_eq!(msg, dec.as_slice());
    }
}
