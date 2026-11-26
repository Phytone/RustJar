
use std::fs::File;
use std::io::{Read, Seek};
use std::path::Path;

use zip::ZipArchive;

pub type ArchiveResult<T> = Result<T, Box<dyn std::error::Error>>;

#[derive(Debug)]
pub struct JarClass {
    pub name: String,
    pub bytes: Vec<u8>,
}

pub struct JarArchive<R: Read + Seek> {
    archive: ZipArchive<R>,
}

impl JarArchive<File> {
    pub fn open(path: impl AsRef<Path>) -> ArchiveResult<Self> {
        let file = File::open(path)?;
        Self::new(file)
    }
}

impl<R: Read + Seek> JarArchive<R> {
    pub fn new(reader: R) -> ArchiveResult<Self> {
        Ok(Self {
            archive: ZipArchive::new(reader)?,
        })
    }

    pub fn entry_count(&self) -> usize {
        self.archive.len()
    }

    pub fn read_classes(&mut self) -> ArchiveResult<Vec<JarClass>> {
        let mut classes = Vec::new();

        for index in 0..self.archive.len() {
            let mut entry = self.archive.by_index(index)?;

            if entry.is_dir() || !entry.name().ends_with(".class") {
                continue;
            }

            let name = entry.name().to_owned();
            let mut bytes = Vec::new();

            entry.read_to_end(&mut bytes)?;

            classes.push(JarClass {
                name,
                bytes,
            });
        }

        Ok(classes)
    }
}
