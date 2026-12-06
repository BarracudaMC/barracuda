#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

//! Barracuda NBT (Named Binary Tag) reader/writer.
//!
//! A small, total implementation of the full NBT tag set the engine needs for
//! registry, chunk and entity payloads. Decoding is depth-bounded and never
//! panics on malformed input — hostile data yields [`NbtError`].
//!
//! Wire format matches the Minecraft network NBT (root compound, empty name).

/// Maximum nesting depth accepted while decoding (defends against stack exhaustion).
pub const MAX_DEPTH: u32 = 64;

/// Errors produced while decoding NBT.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NbtError {
    /// Ran out of bytes mid-read.
    UnexpectedEof,
    /// Nesting exceeded [`MAX_DEPTH`].
    DepthExceeded,
    /// A length prefix was negative or exceeded the remaining bytes.
    InvalidLength(i32),
    /// An unknown tag type byte was encountered.
    UnknownTag(u8),
}

/// A decoded NBT value (full tag set).
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    /// Signed byte.
    Byte(i8),
    /// Signed short.
    Short(i16),
    /// Signed int.
    Int(i32),
    /// Signed long.
    Long(i64),
    /// 32-bit float.
    Float(f32),
    /// 64-bit float.
    Double(f64),
    /// Byte array.
    ByteArray(Vec<u8>),
    /// UTF-8 string.
    String(String),
    /// Heterogeneous list of any tag type.
    List(Vec<Value>),
    /// Compound (ordered key/value).
    Compound(Vec<(String, Value)>),
    /// Array of longs (chunk light masks).
    LongArray(Vec<i64>),
}

impl Value {
    /// Look up a key in a compound, if this is a compound.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&Value> {
        match self {
            Self::Compound(entries) => entries.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    /// The NBT tag type byte for this value.
    fn tag(&self) -> u8 {
        match self {
            Self::Byte(_) => 1,
            Self::Short(_) => 2,
            Self::Int(_) => 3,
            Self::Long(_) => 4,
            Self::Float(_) => 5,
            Self::Double(_) => 6,
            Self::ByteArray(_) => 7,
            Self::String(_) => 8,
            Self::List(_) => 9,
            Self::Compound(_) => 10,
            Self::LongArray(_) => 11,
        }
    }
}

/// Helper to build a compound from key/value pairs.
pub fn compound(entries: Vec<(&str, Value)>) -> Value {
    Value::Compound(
        entries
            .into_iter()
            .map(|(k, v)| (k.to_string(), v))
            .collect(),
    )
}

struct Cursor<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    const fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    fn u8(&mut self) -> Result<u8, NbtError> {
        let b = self
            .buf
            .get(self.pos)
            .copied()
            .ok_or(NbtError::UnexpectedEof)?;
        self.pos += 1;
        Ok(b)
    }

    fn take(&mut self, n: usize) -> Result<&'a [u8], NbtError> {
        let end = self.pos.checked_add(n).ok_or(NbtError::UnexpectedEof)?;
        let s = self.buf.get(self.pos..end).ok_or(NbtError::UnexpectedEof)?;
        self.pos = end;
        Ok(s)
    }

    fn i16(&mut self) -> Result<i16, NbtError> {
        let b: [u8; 2] = self
            .take(2)?
            .try_into()
            .map_err(|_| NbtError::UnexpectedEof)?;
        Ok(i16::from_be_bytes(b))
    }

    fn i32(&mut self) -> Result<i32, NbtError> {
        let b: [u8; 4] = self
            .take(4)?
            .try_into()
            .map_err(|_| NbtError::UnexpectedEof)?;
        Ok(i32::from_be_bytes(b))
    }

    fn i64(&mut self) -> Result<i64, NbtError> {
        let b: [u8; 8] = self
            .take(8)?
            .try_into()
            .map_err(|_| NbtError::UnexpectedEof)?;
        Ok(i64::from_be_bytes(b))
    }

    fn f32(&mut self) -> Result<f32, NbtError> {
        Ok(f32::from_bits(self.i32()? as u32))
    }

    fn f64(&mut self) -> Result<f64, NbtError> {
        Ok(f64::from_bits(self.i64()? as u64))
    }

    fn string(&mut self) -> Result<String, NbtError> {
        let len = i32::from(self.i16()?) as usize;
        let raw = self.take(len)?;
        String::from_utf8(raw.to_vec()).map_err(|_| NbtError::InvalidLength(len as i32))
    }

    fn payload(&mut self, tag: u8, depth: u32) -> Result<Value, NbtError> {
        if depth > MAX_DEPTH {
            return Err(NbtError::DepthExceeded);
        }
        match tag {
            1 => Ok(Value::Byte(self.u8()? as i8)),
            2 => Ok(Value::Short(self.i16()?)),
            3 => Ok(Value::Int(self.i32()?)),
            4 => Ok(Value::Long(self.i64()?)),
            5 => Ok(Value::Float(self.f32()?)),
            6 => Ok(Value::Double(self.f64()?)),
            7 => {
                let len = self.i32()?;
                if len < 0 {
                    return Err(NbtError::InvalidLength(len));
                }
                Ok(Value::ByteArray(self.take(len as usize)?.to_vec()))
            }
            8 => Ok(Value::String(self.string()?)),
            9 => {
                let elem = self.u8()?;
                let len = self.i32()?;
                if len < 0 {
                    return Err(NbtError::InvalidLength(len));
                }
                let mut items = Vec::new();
                for _ in 0..len {
                    items.push(self.payload(elem, depth + 1)?);
                }
                Ok(Value::List(items))
            }
            10 => {
                let mut entries = Vec::new();
                loop {
                    let child = self.u8()?;
                    if child == 0 {
                        break;
                    }
                    let name = self.string()?;
                    let value = self.payload(child, depth + 1)?;
                    entries.push((name, value));
                }
                Ok(Value::Compound(entries))
            }
            11 => {
                let len = self.i32()?;
                if len < 0 {
                    return Err(NbtError::InvalidLength(len));
                }
                let mut items = Vec::with_capacity(len as usize);
                for _ in 0..len {
                    items.push(self.i64()?);
                }
                Ok(Value::LongArray(items))
            }
            other => Err(NbtError::UnknownTag(other)),
        }
    }
}

/// Decode a root compound from `buf`.
///
/// # Errors
///
/// Returns an [`NbtError`] for truncated, too-deep, or unknown-tag input.
pub fn decode(buf: &[u8]) -> Result<Value, NbtError> {
    let mut c = Cursor::new(buf);
    let root = c.u8()?;
    if root != 10 {
        return Err(NbtError::UnknownTag(root));
    }
    let _name = c.string()?;
    c.payload(10, 0)
}

/// Encode a value as a root compound (big-endian, empty root name).
#[must_use]
pub fn encode(value: &Value) -> Vec<u8> {
    let mut out = Vec::new();
    out.push(10u8); // compound
    out.extend_from_slice(&0u16.to_be_bytes()); // empty root name
    write_payload(&mut out, value);
    out
}

fn write_payload(out: &mut Vec<u8>, value: &Value) {
    match value {
        Value::Byte(v) => out.push(*v as u8),
        Value::Short(v) => out.extend_from_slice(&v.to_be_bytes()),
        Value::Int(v) => out.extend_from_slice(&v.to_be_bytes()),
        Value::Long(v) => out.extend_from_slice(&v.to_be_bytes()),
        Value::Float(v) => out.extend_from_slice(&v.to_bits().to_be_bytes()),
        Value::Double(v) => out.extend_from_slice(&v.to_bits().to_be_bytes()),
        Value::ByteArray(items) => {
            out.extend_from_slice(&(items.len() as i32).to_be_bytes());
            out.extend_from_slice(items);
        }
        Value::String(s) => {
            let len = s.len().min(i32::MAX as usize) as u16;
            out.extend_from_slice(&len.to_be_bytes());
            out.extend_from_slice(s.as_bytes());
        }
        Value::List(items) => {
            let elem = items.first().map_or(0, Value::tag);
            out.push(elem);
            out.extend_from_slice(&(items.len() as i32).to_be_bytes());
            for v in items {
                write_payload(out, v);
            }
        }
        Value::Compound(entries) => {
            for (k, v) in entries {
                out.push(v.tag());
                write_string(out, k);
                write_payload(out, v);
            }
            out.push(0); // end
        }
        Value::LongArray(items) => {
            out.extend_from_slice(&(items.len() as i32).to_be_bytes());
            for i in items {
                out.extend_from_slice(&i.to_be_bytes());
            }
        }
    }
}

fn write_string(out: &mut Vec<u8>, s: &str) {
    let len = s.len().min(i32::MAX as usize) as u16;
    out.extend_from_slice(&len.to_be_bytes());
    out.extend_from_slice(s.as_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_compound() {
        let v = compound(vec![
            ("name", Value::String("barracuda".into())),
            ("x", Value::Int(42)),
            ("nested", compound(vec![("y", Value::Long(7))])),
        ]);
        let enc = encode(&v);
        let dec = decode(&enc).unwrap_or(Value::Int(-1));
        assert_eq!(dec.get("name"), Some(&Value::String("barracuda".into())));
        assert_eq!(dec.get("x"), Some(&Value::Int(42)));
    }

    #[test]
    fn roundtrip_list_and_arrays() {
        let v = compound(vec![
            (
                "list",
                Value::List(vec![compound(vec![("a", Value::Int(1))])]),
            ),
            ("bytes", Value::ByteArray(vec![1, 2, 3])),
            ("longs", Value::LongArray(vec![0, -1])),
        ]);
        let enc = encode(&v);
        let dec = decode(&enc).unwrap_or(Value::Int(-1));
        assert!(matches!(dec.get("list"), Some(Value::List(_))));
        assert_eq!(dec.get("bytes"), Some(&Value::ByteArray(vec![1, 2, 3])));
        assert_eq!(dec.get("longs"), Some(&Value::LongArray(vec![0, -1])));
    }

    #[test]
    fn truncated_is_error_not_panic() {
        assert_eq!(decode(&[10, 0]), Err(NbtError::UnexpectedEof));
    }

    #[test]
    fn bad_root_tag() {
        assert_eq!(decode(&[99, 0, 0]), Err(NbtError::UnknownTag(99)));
    }
}
