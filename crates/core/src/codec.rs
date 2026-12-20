//! Zero-copy packet codec (Valence-style).
//! Bounds-checked VarInt/UUID/Vec3/bytes/string reads and writes.
//! Mirrors the C `bc_packet_*` API but in safe Rust.

use crate::math::Vec3;
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum CodecError {
    #[error("buffer overflow: needed {needed} bytes, have {have}")]
    BufferOverflow { needed: usize, have: usize },
    #[error("buffer underflow: needed {needed} bytes, have {have}")]
    BufferUnderflow { needed: usize, have: usize },
    #[error("invalid varint at offset {offset}")]
    InvalidVarInt { offset: usize },
    #[error("string too long: {len} bytes (max {max})")]
    StringTooLong { len: usize, max: usize },
    #[error("invalid UTF-8 in string at offset {offset}")]
    InvalidUtf8 { offset: usize },
    #[error("read past end of buffer")]
    ReadPastEnd,
}

pub type Result<T> = std::result::Result<T, CodecError>;

/// A packet buffer with read/write cursors. All operations are bounds-checked.
pub struct Packet {
    buffer: Vec<u8>,
    write_pos: usize,
    read_pos: usize,
}

impl Packet {
    pub fn new(capacity: usize) -> Self {
        Self {
            buffer: vec![0u8; capacity],
            write_pos: 0,
            read_pos: 0,
        }
    }

    pub fn from_slice(data: &[u8]) -> Self {
        let mut buffer = vec![0u8; data.len()];
        buffer.copy_from_slice(data);
        Self {
            buffer,
            write_pos: data.len(),
            read_pos: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.write_pos
    }

    pub fn is_empty(&self) -> usize {
        self.write_pos
    }

    pub fn remaining(&self) -> usize {
        self.write_pos.saturating_sub(self.read_pos)
    }

    pub fn rewind(&mut self) {
        self.read_pos = 0;
    }

    pub fn buffer(&self) -> &[u8] {
        &self.buffer[..self.write_pos]
    }

    /// Ensure `additional` bytes can be written without overflow.
    fn ensure_write(&self, additional: usize) -> Result<()> {
        if self.write_pos.checked_add(additional).unwrap_or(usize::MAX) > self.buffer.len() {
            return Err(CodecError::BufferOverflow {
                needed: self.write_pos + additional,
                have: self.buffer.len(),
            });
        }
        Ok(())
    }

    /// Ensure `additional` bytes can be read without underflow.
    fn ensure_read(&self, additional: usize) -> Result<()> {
        if self.read_pos.checked_add(additional).unwrap_or(usize::MAX) > self.write_pos {
            return Err(CodecError::BufferUnderflow {
                needed: self.read_pos + additional,
                have: self.write_pos - self.read_pos,
            });
        }
        Ok(())
    }

    // ---- Write ----

    pub fn write_u8(&mut self, v: u8) -> Result<()> {
        self.ensure_write(1)?;
        self.buffer[self.write_pos] = v;
        self.write_pos += 1;
        Ok(())
    }

    pub fn write_i32(&mut self, v: i32) -> Result<()> {
        self.ensure_write(4)?;
        self.buffer[self.write_pos..self.write_pos + 4].copy_from_slice(&v.to_be_bytes());
        self.write_pos += 4;
        Ok(())
    }

    pub fn write_i64(&mut self, v: i64) -> Result<()> {
        self.ensure_write(8)?;
        self.buffer[self.write_pos..self.write_pos + 8].copy_from_slice(&v.to_be_bytes());
        self.write_pos += 8;
        Ok(())
    }

    pub fn write_f32(&mut self, v: f32) -> Result<()> {
        self.ensure_write(4)?;
        self.buffer[self.write_pos..self.write_pos + 4].copy_from_slice(&v.to_be_bytes());
        self.write_pos += 4;
        Ok(())
    }

    pub fn write_f64(&mut self, v: f64) -> Result<()> {
        self.ensure_write(8)?;
        self.buffer[self.write_pos..self.write_pos + 8].copy_from_slice(&v.to_be_bytes());
        self.write_pos += 8;
        Ok(())
    }

    pub fn write_bool(&mut self, v: bool) -> Result<()> {
        self.write_u8(if v { 1 } else { 0 })
    }

    /// Write a Minecraft VarInt (max 5 bytes).
    pub fn write_varint(&mut self, mut v: u32) -> Result<()> {
        let mut bytes = [0u8; 5];
        let mut count = 0;
        loop {
            if (v & 0xFFFFFF80) == 0 {
                bytes[count] = v as u8;
                count += 1;
                self.ensure_write(count)?;
                self.buffer[self.write_pos - count..self.write_pos].copy_from_slice(&bytes[..count]);
                return Ok(());
            } else {
                bytes[count] = ((v & 0x7F) | 0x80) as u8;
                v >>= 7;
                count += 1;
            }
            if count > 5 {
                return Err(CodecError::BufferOverflow {
                    needed: self.write_pos + count,
                    have: self.buffer.len(),
                });
            }
        }
    }

    pub fn write_uuid(&mut self, uuid: &[u8; 16]) -> Result<()> {
        self.ensure_write(16)?;
        self.buffer[self.write_pos..self.write_pos + 16].copy_from_slice(uuid);
        self.write_pos += 16;
        Ok(())
    }

    pub fn write_vec3(&mut self, v: Vec3) -> Result<()> {
        self.write_f32(v.x)?;
        self.write_f32(v.y)?;
        self.write_f32(v.z)
    }

    pub fn write_bytes(&mut self, data: &[u8]) -> Result<()> {
        self.ensure_write(data.len())?;
        self.buffer[self.write_pos..self.write_pos + data.len()].copy_from_slice(data);
        self.write_pos += data.len();
        Ok(())
    }

    /// Write a prefixed string (VarInt length + UTF-8 bytes).
    pub fn write_string(&mut self, s: &str) -> Result<()> {
        let bytes = s.as_bytes();
        self.write_varint(bytes.len() as u32)?;
        self.write_bytes(bytes)
    }

    // ---- Read ----

    pub fn read_u8(&mut self) -> Result<u8> {
        self.ensure_read(1)?;
        let v = self.buffer[self.read_pos];
        self.read_pos += 1;
        Ok(v)
    }

    pub fn read_i32(&mut self) -> Result<i32> {
        self.ensure_read(4)?;
        let v = i32::from_be_bytes(
            self.buffer[self.read_pos..self.read_pos + 4]
                .try_into()
                .map_err(|_| CodecError::ReadPastEnd)?,
        );
        self.read_pos += 4;
        Ok(v)
    }

    pub fn read_i64(&mut self) -> Result<i64> {
        self.ensure_read(8)?;
        let v = i64::from_be_bytes(
            self.buffer[self.read_pos..self.read_pos + 8]
                .try_into()
                .map_err(|_| CodecError::ReadPastEnd)?,
        );
        self.read_pos += 8;
        Ok(v)
    }

    pub fn read_f32(&mut self) -> Result<f32> {
        self.ensure_read(4)?;
        let v = f32::from_be_bytes(
            self.buffer[self.read_pos..self.read_pos + 4]
                .try_into()
                .map_err(|_| CodecError::ReadPastEnd)?,
        );
        self.read_pos += 4;
        Ok(v)
    }

    pub fn read_f64(&mut self) -> Result<f64> {
        self.ensure_read(8)?;
        let v = f64::from_be_bytes(
            self.buffer[self.read_pos..self.read_pos + 8]
                .try_into()
                .map_err(|_| CodecError::ReadPastEnd)?,
        );
        self.read_pos += 8;
        Ok(v)
    }

    pub fn read_bool(&mut self) -> Result<bool> {
        Ok(self.read_u8()? != 0)
    }

    /// Read a Minecraft VarInt.
    pub fn read_varint(&mut self) -> Result<u32> {
        let mut result: u32 = 0;
        for i in 0..5 {
            self.ensure_read(1)?;
            let byte = self.buffer[self.read_pos];
            self.read_pos += 1;
            result |= ((byte & 0x7F) as u32) << (7 * i);
            if (byte & 0x80) == 0 {
                return Ok(result);
            }
        }
        Err(CodecError::InvalidVarInt {
            offset: self.read_pos,
        })
    }

    pub fn read_uuid(&mut self) -> Result<[u8; 16]> {
        self.ensure_read(16)?;
        let mut uuid = [0u8; 16];
        uuid.copy_from_slice(&self.buffer[self.read_pos..self.read_pos + 16]);
        self.read_pos += 16;
        Ok(uuid)
    }

    pub fn read_vec3(&mut self) -> Result<Vec3> {
        Ok(Vec3::new(self.read_f32()?, self.read_f32()?, self.read_f32()?))
    }

    pub fn read_bytes(&mut self, len: usize) -> Result<Vec<u8>> {
        self.ensure_read(len)?;
        let data = self.buffer[self.read_pos..self.read_pos + len].to_vec();
        self.read_pos += len;
        Ok(data)
    }

    /// Read a prefixed string (VarInt length + UTF-8 bytes).
    pub fn read_string(&mut self, max_len: usize) -> Result<String> {
        let len = self.read_varint()? as usize;
        if len > max_len {
            return Err(CodecError::StringTooLong { len, max: max_len });
        }
        let bytes = self.read_bytes(len)?;
        String::from_utf8(bytes).map_err(|e| CodecError::InvalidUtf8 {
            offset: e.utf8_error().valid_up_to(),
        })
    }

    /// Zero-copy read: returns a slice into the internal buffer.
    pub fn read_bytes_slice(&mut self, len: usize) -> Result<&[u8]> {
        self.ensure_read(len)?;
        let data = &self.buffer[self.read_pos..self.read_pos + len];
        self.read_pos += len;
        Ok(data)
    }
}

impl Default for Packet {
    fn default() -> Self {
        Self::new(4096)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn varint_roundtrip() {
        let mut pkt = Packet::new(64);
        for v in [0u32, 1, 127, 128, 16383, 16384, 1000000, u32::MAX] {
            pkt.write_varint(v).unwrap();
        }
        pkt.rewind();
        for v in [0u32, 1, 127, 128, 16383, 16384, 1000000, u32::MAX] {
            assert_eq!(pkt.read_varint().unwrap(), v);
        }
    }

    #[test]
    fn string_roundtrip() {
        let mut pkt = Packet::new(256);
        pkt.write_string("hello world").unwrap();
        pkt.rewind();
        assert_eq!(pkt.read_string(256).unwrap(), "hello world");
    }

    #[test]
    fn bounds_check_overflow() {
        let mut pkt = Packet::new(4);
        assert!(pkt.write_i32(42).is_ok()); // 4 bytes fits exactly
        assert!(pkt.write_u8(1).is_err()); // 1 more would overflow
    }

    #[test]
    fn bounds_check_underflow() {
        let mut pkt = Packet::from_slice(&[1, 2, 3]);
        pkt.read_u8().unwrap();
        pkt.read_u8().unwrap();
        pkt.read_u8().unwrap();
        assert!(pkt.read_u8().is_err()); // nothing left
    }
}
