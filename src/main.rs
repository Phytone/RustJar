use std::env;
use std::fs;
use std::path::Path;
use std::process::ExitCode;

use rust_jar::archive::jar::JarArchive;
use rust_jar::classfile::ClassHeader;
use rust_jar::classfile::reader::ClassReader;
use rust_jar::classfile::constant_pool::{Constant, ConstantPool};

fn read_class(
    name: &str,
    bytes: &[u8],
) -> Result<(), Box<dyn std::error::Error>> {
    let mut reader = ClassReader::new(bytes);

    let header = ClassHeader::parse(&mut reader)?;
    let pool = ConstantPool::parse(&mut reader)?;

    let access_flags = reader.read_u16()?;
    let this_class = reader.read_u16()?;
    let super_class = reader.read_u16()?;

    let class_name = pool.class_name(this_class)?;

    let super_name = if super_class == 0 {
        "<none>"
    } else {
        pool.class_name(super_class)?
    };

    println!("[CLASS] {name}");
    println!("  Name: {class_name}");
    println!("  Extends: {super_name}");

    println!(
        "  Version: {}.{}",
        header.major_version,
        header.minor_version
    );

    println!("  Size: {} bytes", bytes.len());
    println!("  Access flags: 0x{access_flags:04X}");
    println!("  Constant pool slots: {}", pool.len());

    println!();
    println!("  Constant Pool:");

    for (index, constant) in pool.entries().iter().enumerate() {
        if matches!(constant, Constant::Unusable) {
            continue;
        }

        println!("    #{index:<4} {constant:?}");
    }

    println!();

    Ok(())
}

fn archive_reader(
    path: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut archive = JarArchive::open(path)?;

    println!("Archive: {}", path.display());
    println!("Entries: {}", archive.entry_count());

    let classes = archive.read_classes()?;

    println!("Classes: {}", classes.len());
    println!();

    for class in classes {
        if let Err(error) = read_class(&class.name, &class.bytes) {
            eprintln!(
                "[ERROR] {}: {}",
                class.name,
                error
            );
        }
    }

    Ok(())
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let input = env::args()
        .nth(1)
        .ok_or("Usage: RustJar <file>")?;

    let path = Path::new(&input);

    let extension = path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    println!("RustJar Java Decompiler v0.1.0");
    println!();

    match extension.as_str() {
        "class" => {
            let bytes = fs::read(path)?;
            read_class(&input, &bytes)?;
        }

        "jar" | "war" | "zip" => {
            archive_reader(path)?;
        }

        _ => {
            return Err(
                format!("Unsupported file format: {extension}")
                    .into()
            );
        }
    }

    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,

        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}