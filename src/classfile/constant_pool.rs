use super::error::{ClassError, Result};
use super::reader::ClassReader;

#[derive(Debug, Clone)]
pub enum Constant {
    Unusable,

    Utf8(String),
    Integer(i32),
    Float(f32),
    Long(i64),
    Double(f64),

    Class {
        name_index: u16,
    },

    String {
        string_index: u16,
    },

    FieldRef {
        class_index: u16,
        name_and_type_index: u16,
    },

    MethodRef {
        class_index: u16,
        name_and_type_index: u16,
    },

    InterfaceMethodRef {
        class_index: u16,
        name_and_type_index: u16,
    },

    NameAndType {
        name_index: u16,
        descriptor_index: u16,
    },

    MethodHandle {
        reference_kind: u8,
        reference_index: u16,
    },

    MethodType {
        descriptor_index: u16,
    },

    Dynamic {
        bootstrap_method_attr_index: u16,
        name_and_type_index: u16,
    },

    InvokeDynamic {
        bootstrap_method_attr_index: u16,
        name_and_type_index: u16,
    },

    Module {
        name_index: u16,
    },

    Package {
        name_index: u16,
    },
}

#[derive(Debug)]
pub struct ConstantPool {
    entries: Vec<Constant>,
}

impl ConstantPool {
    pub fn parse(reader: &mut ClassReader<'_>) -> Result<Self> {
        let count = reader.read_u16()? as usize;

        if count == 0 {
            return Err(ClassError::InvalidFormat(
                "Constant pool count cannot be zero".into(),
            ));
        }

        let mut entries = Vec::with_capacity(count);

        // JVM constant pool indices start at 1.
        entries.push(Constant::Unusable);

        while entries.len() < count {
            let tag = reader.read_u8()?;

            let constant = match tag {
                1 => {
                    let length = reader.read_u16()? as usize;
                    let bytes = reader.read_bytes(length)?;

                    Constant::Utf8(decode_modified_utf8(bytes)?)
                }

                3 => Constant::Integer(reader.read_i32()?),

                4 => Constant::Float(reader.read_f32()?),

                5 => Constant::Long(reader.read_i64()?),

                6 => Constant::Double(reader.read_f64()?),

                7 => Constant::Class {
                    name_index: reader.read_u16()?,
                },

                8 => Constant::String {
                    string_index: reader.read_u16()?,
                },

                9 => Constant::FieldRef {
                    class_index: reader.read_u16()?,
                    name_and_type_index: reader.read_u16()?,
                },

                10 => Constant::MethodRef {
                    class_index: reader.read_u16()?,
                    name_and_type_index: reader.read_u16()?,
                },

                11 => Constant::InterfaceMethodRef {
                    class_index: reader.read_u16()?,
                    name_and_type_index: reader.read_u16()?,
                },

                12 => Constant::NameAndType {
                    name_index: reader.read_u16()?,
                    descriptor_index: reader.read_u16()?,
                },

                15 => Constant::MethodHandle {
                    reference_kind: reader.read_u8()?,
                    reference_index: reader.read_u16()?,
                },

                16 => Constant::MethodType {
                    descriptor_index: reader.read_u16()?,
                },

                17 => Constant::Dynamic {
                    bootstrap_method_attr_index: reader.read_u16()?,
                    name_and_type_index: reader.read_u16()?,
                },

                18 => Constant::InvokeDynamic {
                    bootstrap_method_attr_index: reader.read_u16()?,
                    name_and_type_index: reader.read_u16()?,
                },

                19 => Constant::Module {
                    name_index: reader.read_u16()?,
                },

                20 => Constant::Package {
                    name_index: reader.read_u16()?,
                },

                _ => {
                    return Err(ClassError::InvalidConstantTag(tag));
                }
            };

            let wide = matches!(
                constant,
                Constant::Long(_) | Constant::Double(_)
            );

            entries.push(constant);

            // Long and Double occupy two constant pool slots.
            if wide {
                if entries.len() >= count {
                    return Err(ClassError::InvalidFormat(
                        "Invalid wide constant pool entry".into(),
                    ));
                }

                entries.push(Constant::Unusable);
            }
        }

        Ok(Self { entries })
    }

    pub fn get(&self, index: u16) -> Result<&Constant> {
        match self.entries.get(index as usize) {
            Some(Constant::Unusable) | None => {
                Err(ClassError::InvalidConstantIndex(index))
            }

            Some(constant) => Ok(constant),
        }
    }

    pub fn utf8(&self, index: u16) -> Result<&str> {
        match self.get(index)? {
            Constant::Utf8(value) => Ok(value),

            _ => Err(ClassError::InvalidConstantType(index)),
        }
    }

    pub fn class_name(&self, index: u16) -> Result<&str> {
        match self.get(index)? {
            Constant::Class { name_index } => {
                self.utf8(*name_index)
            }

            _ => Err(ClassError::InvalidConstantType(index)),
        }
    }

    pub fn string(&self, index: u16) -> Result<&str> {
        match self.get(index)? {
            Constant::String { string_index } => {
                self.utf8(*string_index)
            }

            _ => Err(ClassError::InvalidConstantType(index)),
        }
    }

    pub fn name_and_type(&self, index: u16) -> Result<(&str, &str)> {
        match self.get(index)? {
            Constant::NameAndType {
                name_index,
                descriptor_index,
            } => {
                Ok((
                    self.utf8(*name_index)?,
                    self.utf8(*descriptor_index)?,
                ))
            }

            _ => Err(ClassError::InvalidConstantType(index)),
        }
    }

    pub fn len(&self) -> usize {
        self.entries.len().saturating_sub(1)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn entries(&self) -> &[Constant] {
        &self.entries
    }
}

fn decode_modified_utf8(bytes: &[u8]) -> Result<String> {
    let mut units = Vec::with_capacity(bytes.len());
    let mut index = 0;

    while index < bytes.len() {
        let first = bytes[index];

        match first {
            0x01..=0x7F => {
                units.push(first as u16);
                index += 1;
            }

            0xC0..=0xDF => {
                let second = *bytes
                    .get(index + 1)
                    .ok_or(ClassError::InvalidUtf8)?;

                if second & 0xC0 != 0x80 {
                    return Err(ClassError::InvalidUtf8);
                }

                let value = (((first & 0x1F) as u16) << 6)
                    | ((second & 0x3F) as u16);

                if value != 0 && value < 0x80 {
                    return Err(ClassError::InvalidUtf8);
                }

                units.push(value);
                index += 2;
            }

            0xE0..=0xEF => {
                let second = *bytes
                    .get(index + 1)
                    .ok_or(ClassError::InvalidUtf8)?;

                let third = *bytes
                    .get(index + 2)
                    .ok_or(ClassError::InvalidUtf8)?;

                if second & 0xC0 != 0x80
                    || third & 0xC0 != 0x80
                {
                    return Err(ClassError::InvalidUtf8);
                }

                let value = (((first & 0x0F) as u16) << 12)
                    | (((second & 0x3F) as u16) << 6)
                    | ((third & 0x3F) as u16);

                if value < 0x800 {
                    return Err(ClassError::InvalidUtf8);
                }

                units.push(value);
                index += 3;
            }

            _ => return Err(ClassError::InvalidUtf8),
        }
    }

    String::from_utf16(&units)
        .map_err(|_| ClassError::InvalidUtf8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_utf8_constant() {
        let bytes = [
            0x00, 0x02,
            0x01,
            0x00, 0x04,
            b'T', b'e', b's', b't',
        ];

        let mut reader = ClassReader::new(&bytes);
        let pool = ConstantPool::parse(&mut reader).unwrap();

        assert_eq!(pool.utf8(1).unwrap(), "Test");
    }

    #[test]
    fn decodes_modified_null() {
        let bytes = [0xC0, 0x80];

        assert_eq!(
            decode_modified_utf8(&bytes).unwrap(),
            "\0"
        );
    }

    #[test]
    fn rejects_invalid_tag() {
        let bytes = [0x00, 0x02, 0xFF];
        let mut reader = ClassReader::new(&bytes);

        assert!(ConstantPool::parse(&mut reader).is_err());
    }

    #[test]
    fn parses_wide_constant() {
        let bytes = [
            0x00, 0x03,
            0x05,
            0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x2A,
        ];

        let mut reader = ClassReader::new(&bytes);
        let pool = ConstantPool::parse(&mut reader).unwrap();

        assert!(matches!(
            pool.get(1).unwrap(),
            Constant::Long(42)
        ));

        assert!(pool.get(2).is_err());
    }

    #[test]
    fn resolves_class_name() {
        let bytes = [
            0x00, 0x03,
            0x01, 0x00, 0x04,
            b'T', b'e', b's', b't',
            0x07, 0x00, 0x01,
        ];

        let mut reader = ClassReader::new(&bytes);
        let pool = ConstantPool::parse(&mut reader).unwrap();

        assert_eq!(pool.class_name(2).unwrap(), "Test");
    }
}