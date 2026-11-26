pub mod error;
pub mod reader;
pub mod constant_pool;

use error::{ClassError, Result};
use reader::ClassReader;

pub const CLASS_MAGIC: u32 = 0xCAFEBABE;

#[derive(Debug)]
pub struct ClassHeader {
    pub minor_version: u16,
    pub major_version: u16,
}

impl ClassHeader {
    pub fn parse(reader: &mut ClassReader<'_>) -> Result<Self> {
        let magic = reader.read_u32()?;

        if magic != CLASS_MAGIC {
            return Err(ClassError::InvalidMagic(magic));
        }

        let minor_version = reader.read_u16()?;
        let major_version = reader.read_u16()?;

        Ok(Self {
            minor_version,
            major_version,
        })
    }

    pub fn java_version(&self) -> Option<u16> {
        match self.major_version {
            45 => Some(1),
            46.. => Some(self.major_version - 44),
            _ => None,
        }
    }

    pub fn is_preview(&self) -> bool {
        self.major_version >= 56
            && self.minor_version == 65535
    }
}