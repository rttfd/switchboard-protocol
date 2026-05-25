//! CRC-16/XMODEM.

/// Compute CRC-16/XMODEM over a byte slice.
///
/// Polynomial: 0x1021, init: 0x0000, no final XOR.
#[must_use]
pub fn crc16(data: &[u8]) -> u16 {
    let mut crc: u16 = 0x0000;
    for &byte in data {
        crc ^= u16::from(byte) << 8;
        for _ in 0..8 {
            if crc & 0x8000 != 0 {
                crc = (crc << 1) ^ 0x1021;
            } else {
                crc <<= 1;
            }
        }
    }
    crc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_vector() {
        // "123456789" -> 0x31C3 for CRC-16/XMODEM
        assert_eq!(crc16(b"123456789"), 0x31C3);
    }

    #[test]
    fn empty_input() {
        assert_eq!(crc16(&[]), 0x0000);
    }

    #[test]
    fn single_byte() {
        // Verify deterministic output
        let a = crc16(&[0xAA]);
        let b = crc16(&[0xAA]);
        assert_eq!(a, b);
        assert_ne!(a, 0);
    }
}
