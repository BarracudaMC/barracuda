#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

//! Barracuda world storage: the `BCCH` chunk container.
//!
//! `BCCH` is the on-disk/wire chunk format used by the engine and decoded by the
//! `scripts/chunk_dump.py` helper. Layout (big-endian):
//!
//! ```text
//! [u32 magic "BCCH"][i32 size][u16 palette_len][u16 palette...]
//! [u8 bits_per_block][packed bitstream]
//! ```

/// Magic number `0x42434843` (`"BCCH"`).
pub const BCCH_MAGIC: u32 = 0x4243_4843;

/// Errors produced while decoding a chunk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorldError {
    /// Not a `BCCH` container.
    BadMagic(u32),
    /// Ran out of bytes mid-read.
    UnexpectedEof,
    /// A size or palette length was negative.
    InvalidSize(i32),
}

/// A decoded chunk: a palette plus a packed bitstream.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chunk {
    size: i32,
    palette: Vec<u16>,
    bits: u8,
    packed: Vec<u8>,
}

impl Chunk {
    /// Edge length in blocks.
    #[must_use]
    pub const fn size(&self) -> i32 {
        self.size
    }

    /// Palette of block ids referenced by the bitstream.
    #[must_use]
    pub fn palette(&self) -> &[u16] {
        &self.palette
    }

    /// Bits per block.
    #[must_use]
    pub const fn bits(&self) -> u8 {
        self.bits
    }

    /// Decode a `BCCH` chunk.
    ///
    /// # Errors
    ///
    /// Returns [`WorldError`] for bad magic, truncation, or negative sizes.
    pub fn decode(buf: &[u8]) -> Result<Self, WorldError> {
        let mut pos = 0usize;
        let magic = read_u32(buf, &mut pos)?;
        if magic != BCCH_MAGIC {
            return Err(WorldError::BadMagic(magic));
        }
        let size = read_i32(buf, &mut pos)?;
        if size <= 0 {
            return Err(WorldError::InvalidSize(size));
        }
        let plen = read_u16(buf, &mut pos)? as usize;
        let mut palette = Vec::with_capacity(plen);
        for _ in 0..plen {
            palette.push(read_u16(buf, &mut pos)?);
        }
        let bits = buf.get(pos).copied().ok_or(WorldError::UnexpectedEof)?;
        pos += 1;
        let packed = buf.get(pos..).ok_or(WorldError::UnexpectedEof)?.to_vec();
        Ok(Self {
            size,
            palette,
            bits,
            packed,
        })
    }

    /// Block id at linear index `idx` (palette-resolved), or `0` when out of range.
    #[must_use]
    pub fn block_at(&self, idx: usize) -> u16 {
        let bits = usize::from(self.bits);
        let start = idx * bits;
        let mut palette_idx: u32 = 0;
        for k in 0..bits {
            let bitpos = start + k;
            let byte = bitpos >> 3;
            let bit = bitpos & 7;
            let set = self.packed.get(byte).is_some_and(|b| ((b >> bit) & 1) == 1);
            if set {
                palette_idx |= 1 << k;
            }
        }
        self.palette.get(palette_idx as usize).copied().unwrap_or(0)
    }
}

fn read_u16(buf: &[u8], pos: &mut usize) -> Result<u16, WorldError> {
    let b: [u8; 2] = buf
        .get(*pos..*pos + 2)
        .ok_or(WorldError::UnexpectedEof)?
        .try_into()
        .map_err(|_| WorldError::UnexpectedEof)?;
    *pos += 2;
    Ok(u16::from_be_bytes(b))
}

fn read_u32(buf: &[u8], pos: &mut usize) -> Result<u32, WorldError> {
    let b: [u8; 4] = buf
        .get(*pos..*pos + 4)
        .ok_or(WorldError::UnexpectedEof)?
        .try_into()
        .map_err(|_| WorldError::UnexpectedEof)?;
    *pos += 4;
    Ok(u32::from_be_bytes(b))
}

fn read_i32(buf: &[u8], pos: &mut usize) -> Result<i32, WorldError> {
    Ok(read_u32(buf, pos)? as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build_chunk() -> Vec<u8> {
        let mut v = Vec::new();
        v.extend_from_slice(&BCCH_MAGIC.to_be_bytes());
        v.extend_from_slice(&2i32.to_be_bytes()); // size
        v.extend_from_slice(&2u16.to_be_bytes()); // palette len
        v.extend_from_slice(&1u16.to_be_bytes()); // palette[0]
        v.extend_from_slice(&7u16.to_be_bytes()); // palette[1]
        v.push(1); // bits per block
        v.push(0b0000_0010); // block 1 -> palette idx 1 -> id 7
        v
    }

    #[test]
    fn decodes_valid_chunk() {
        let c = Chunk::decode(&build_chunk()).unwrap_or(Chunk {
            size: 0,
            palette: vec![],
            bits: 0,
            packed: vec![],
        });
        assert_eq!(c.size(), 2);
        assert_eq!(c.bits(), 1);
        assert_eq!(c.block_at(1), 7);
        assert_eq!(c.block_at(0), 1);
    }

    #[test]
    fn bad_magic() {
        let mut v = build_chunk();
        for byte in v.iter_mut().take(4) {
            *byte = 0;
        }
        assert_eq!(Chunk::decode(&v), Err(WorldError::BadMagic(0)));
    }

    #[test]
    fn truncated() {
        assert_eq!(Chunk::decode(&[0x42, 0x43]), Err(WorldError::UnexpectedEof));
    }
}
