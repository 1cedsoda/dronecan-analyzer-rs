//! Type utilities for DroneCAN data structures

use bytes::{Buf, BufMut};

/// Trait for types that can be encoded to DroneCAN wire format
pub trait Encode {
    fn encode<B: BufMut>(&self, buf: &mut B) -> Result<(), std::io::Error>;
}

/// Trait for types that can be decoded from DroneCAN wire format
pub trait Decode: Sized {
    fn decode<B: Buf>(buf: &mut B) -> Result<Self, std::io::Error>;
}

// Implement for primitive types
impl Encode for u8 {
    fn encode<B: BufMut>(&self, buf: &mut B) -> Result<(), std::io::Error> {
        buf.put_u8(*self);
        Ok(())
    }
}

impl Decode for u8 {
    fn decode<B: Buf>(buf: &mut B) -> Result<Self, std::io::Error> {
        if buf.remaining() < 1 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::UnexpectedEof,
                "Not enough bytes to decode u8",
            ));
        }
        Ok(buf.get_u8())
    }
}

impl Encode for u16 {
    fn encode<B: BufMut>(&self, buf: &mut B) -> Result<(), std::io::Error> {
        buf.put_u16_le(*self);
        Ok(())
    }
}

impl Decode for u16 {
    fn decode<B: Buf>(buf: &mut B) -> Result<Self, std::io::Error> {
        if buf.remaining() < 2 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::UnexpectedEof,
                "Not enough bytes to decode u16",
            ));
        }
        Ok(buf.get_u16_le())
    }
}

impl Encode for u32 {
    fn encode<B: BufMut>(&self, buf: &mut B) -> Result<(), std::io::Error> {
        buf.put_u32_le(*self);
        Ok(())
    }
}

impl Decode for u32 {
    fn decode<B: Buf>(buf: &mut B) -> Result<Self, std::io::Error> {
        if buf.remaining() < 4 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::UnexpectedEof,
                "Not enough bytes to decode u32",
            ));
        }
        Ok(buf.get_u32_le())
    }
}

impl Encode for u64 {
    fn encode<B: BufMut>(&self, buf: &mut B) -> Result<(), std::io::Error> {
        buf.put_u64_le(*self);
        Ok(())
    }
}

impl Decode for u64 {
    fn decode<B: Buf>(buf: &mut B) -> Result<Self, std::io::Error> {
        if buf.remaining() < 8 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::UnexpectedEof,
                "Not enough bytes to decode u64",
            ));
        }
        Ok(buf.get_u64_le())
    }
}

impl Encode for f32 {
    fn encode<B: BufMut>(&self, buf: &mut B) -> Result<(), std::io::Error> {
        buf.put_f32_le(*self);
        Ok(())
    }
}

impl Decode for f32 {
    fn decode<B: Buf>(buf: &mut B) -> Result<Self, std::io::Error> {
        if buf.remaining() < 4 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::UnexpectedEof,
                "Not enough bytes to decode f32",
            ));
        }
        Ok(buf.get_f32_le())
    }
}

impl Encode for f64 {
    fn encode<B: BufMut>(&self, buf: &mut B) -> Result<(), std::io::Error> {
        buf.put_f64_le(*self);
        Ok(())
    }
}

impl Decode for f64 {
    fn decode<B: Buf>(buf: &mut B) -> Result<Self, std::io::Error> {
        if buf.remaining() < 8 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::UnexpectedEof,
                "Not enough bytes to decode f64",
            ));
        }
        Ok(buf.get_f64_le())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bytes::BytesMut;

    #[test]
    fn test_encode_decode_u32() {
        let mut buf = BytesMut::new();
        let value = 0x12345678u32;
        
        value.encode(&mut buf).unwrap();
        assert_eq!(buf.len(), 4);
        
        let decoded = u32::decode(&mut buf).unwrap();
        assert_eq!(decoded, value);
    }

    #[test]
    fn test_encode_decode_f32() {
        let mut buf = BytesMut::new();
        let value = 3.14159f32;
        
        value.encode(&mut buf).unwrap();
        let decoded = f32::decode(&mut buf).unwrap();
        
        assert!((decoded - value).abs() < 0.0001);
    }
}
