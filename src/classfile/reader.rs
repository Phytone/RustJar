use super::error::{ClassError, Result};

#[derive(Debug)]
pub struct ClassReader<'a> {
    data: &'a [u8],
    position: usize,
}

impl<'a> ClassReader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self {
            data,
            position: 0,
        }
    }

    pub fn position(&self) -> usize {
        self.position
    }

    pub fn remaining(&self) -> usize {
        self.data.len() - self.position
    }

    pub fn is_eof(&self) -> bool {
        self.remaining() == 0
    }

    pub fn read_bytes(&mut self, length: usize) -> Result<&'a [u8]> {
        if length > self.remaining() {
            return Err(ClassError::UnexpectedEof {
                offset: self.position,
                requested: length,
            });
        }

        let start = self.position;
        self.position += length;

        Ok(&self.data[start..self.position])
    }

    pub fn read_u8(&mut self) -> Result<u8> {
        Ok(self.read_bytes(1)?[0])
    }

    pub fn read_u16(&mut self) -> Result<u16> {
        let bytes = self.read_bytes(2)?;

        Ok(u16::from_be_bytes([
            bytes[0],
            bytes[1],
        ]))
    }

    pub fn read_u32(&mut self) -> Result<u32> {
        let bytes = self.read_bytes(4)?;

        Ok(u32::from_be_bytes([
            bytes[0],
            bytes[1],
            bytes[2],
            bytes[3],
        ]))
    }

    pub fn read_u64(&mut self) -> Result<u64> {
        let high = self.read_u32()? as u64;
        let low = self.read_u32()? as u64;

        Ok((high << 32) | low)
    }

    pub fn read_i8(&mut self) -> Result<i8> {
        Ok(self.read_u8()? as i8)
    }

    pub fn read_i16(&mut self) -> Result<i16> {
        Ok(self.read_u16()? as i16)
    }

    pub fn read_i32(&mut self) -> Result<i32> {
        Ok(self.read_u32()? as i32)
    }

    pub fn read_i64(&mut self) -> Result<i64> {
        Ok(self.read_u64()? as i64)
    }

    pub fn read_f32(&mut self) -> Result<f32> {
        Ok(f32::from_bits(self.read_u32()?))
    }

    pub fn read_f64(&mut self) -> Result<f64> {
        Ok(f64::from_bits(self.read_u64()?))
    }

    pub fn skip(&mut self, length: usize) -> Result<()> {
        self.read_bytes(length)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_big_endian() {
        let data = [0xCA, 0xFE, 0xBA, 0xBE];
        let mut reader = ClassReader::new(&data);

        assert_eq!(reader.read_u32().unwrap(), 0xCAFEBABE);
        assert!(reader.is_eof());
    }

    #[test]
    fn handles_unexpected_eof() {
        let data = [0x01];
        let mut reader = ClassReader::new(&data);

        assert!(reader.read_u32().is_err());
        assert_eq!(reader.position(), 0);
    }

    #[test]
    fn reads_signed_values() {
        let data = [0xFF, 0xFF];
        let mut reader = ClassReader::new(&data);

        assert_eq!(reader.read_i16().unwrap(), -1);
    }
}