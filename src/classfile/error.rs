use std::fmt;

#[derive(Debug)]
pub enum ClassError {
    UnexpectedEof {
        offset: usize,
        requested: usize,
    },
    InvalidMagic(u32),
    InvalidConstantTag(u8),
    InvalidConstantIndex(u16),
    InvalidConstantType(u16),
    InvalidUtf8,
    InvalidDescriptor(String),
    InvalidFormat(String),
}

impl fmt::Display for ClassError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnexpectedEof { offset, requested } => {
                write!(
                    f,
                    "Unexpected EOF at offset {offset}, \
                     requested {requested} bytes"
                )
            }

            Self::InvalidMagic(magic) => {
                write!(f, "Invalid class magic: 0x{magic:08X}")
            }

            Self::InvalidConstantTag(tag) => {
                write!(f, "Invalid constant pool tag: {tag}")
            }

            Self::InvalidConstantIndex(index) => {
                write!(f, "Invalid constant pool index: {index}")
            }

            Self::InvalidConstantType(index) => {
                write!(f, "Invalid constant type at index {index}")
            }

            Self::InvalidUtf8 => {
                write!(f, "Invalid modified UTF-8 string")
            }

            Self::InvalidDescriptor(value) => {
                write!(f, "Invalid JVM descriptor: {value}")
            }

            Self::InvalidFormat(message) => {
                write!(f, "Invalid class format: {message}")
            }
        }
    }
}

impl std::error::Error for ClassError {}

pub type Result<T> = std::result::Result<T, ClassError>;