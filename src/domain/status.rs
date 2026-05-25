//! Device status response payload.

/// Parsed STATUS response.
#[derive(Debug, Clone)]
pub struct DeviceStatus {
    /// Uptime in milliseconds.
    pub uptime_ms: u32,
    /// Relay states (true = ON) for channels 0–7.
    pub relays: [bool; 8],
    /// Last ADC raw readings for channels 0–3.
    pub adc_last: [i16; 4],
    /// Status flags (device-defined).
    pub flags: u8,
}

impl DeviceStatus {
    /// Total payload size: u32(4) + u8[8](8) + i16[4](8) + u8(1) = 21 bytes.
    pub const PAYLOAD_SIZE: usize = 21;

    /// Decode from a payload slice.
    pub fn from_bytes(data: &[u8]) -> Option<Self> {
        if data.len() < Self::PAYLOAD_SIZE {
            return None;
        }

        let uptime_ms = u32::from_le_bytes([data[0], data[1], data[2], data[3]]);

        let mut relays = [false; 8];
        for i in 0..8 {
            relays[i] = data[4 + i] != 0;
        }

        let mut adc_last = [0i16; 4];
        for i in 0..4 {
            let offset = 12 + i * 2;
            adc_last[i] = i16::from_le_bytes([data[offset], data[offset + 1]]);
        }

        let flags = data[20];

        Some(Self {
            uptime_ms,
            relays,
            adc_last,
            flags,
        })
    }

    /// Encode into a byte buffer. Returns the number of bytes written.
    pub fn to_bytes(&self, buf: &mut [u8]) -> Option<usize> {
        if buf.len() < Self::PAYLOAD_SIZE {
            return None;
        }

        buf[0..4].copy_from_slice(&self.uptime_ms.to_le_bytes());

        for i in 0..8 {
            buf[4 + i] = if self.relays[i] { 1 } else { 0 };
        }

        for i in 0..4 {
            let offset = 12 + i * 2;
            buf[offset..offset + 2].copy_from_slice(&self.adc_last[i].to_le_bytes());
        }

        buf[20] = self.flags;

        Some(Self::PAYLOAD_SIZE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let status = DeviceStatus {
            uptime_ms: 12345,
            relays: [true, false, true, false, false, true, false, true],
            adc_last: [100, -200, 300, -400],
            flags: 0x03,
        };

        let mut buf = [0u8; DeviceStatus::PAYLOAD_SIZE];
        let n = status.to_bytes(&mut buf).unwrap();
        assert_eq!(n, DeviceStatus::PAYLOAD_SIZE);

        let decoded = DeviceStatus::from_bytes(&buf).unwrap();
        assert_eq!(decoded.uptime_ms, 12345);
        assert_eq!(decoded.relays, [true, false, true, false, false, true, false, true]);
        assert_eq!(decoded.adc_last, [100, -200, 300, -400]);
        assert_eq!(decoded.flags, 0x03);
    }
}
