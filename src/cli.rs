use std::fs;
use std::io;
use std::path::Path;
use std::path::PathBuf;

use crate::pdf;

fn welcome() {
    let title: &str = env!("CARGO_PKG_NAME");
    let version: &str = env!("CARGO_PKG_VERSION");
    let description: &str = env!("CARGO_PKG_DESCRIPTION");

    println!("Welcome to {title} v{version}");
    println!("{description}");
}

fn get_user_input() -> PathBuf {
    let mut path: String = String::new();

    println!("Enter your PDF file path:");

    io::stdin().read_line(&mut path).expect("Not a valid path");
    PathBuf::from(path.trim())
}

fn validate_file(file_path: &Path) -> bool {
    let is_file: bool = file_path.is_file();
    let is_pdf: bool = match file_path.extension() {
        Some(extension) => extension.eq_ignore_ascii_case("pdf"),
        None => false,
    };
    is_file && is_pdf
}

fn get_info(file_path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let file_content: Vec<u8> = fs::read(file_path)?;

    if !file_content.starts_with(b"%PDF-") {
        return Err("Not a valid pdf file".into());
    }

    let version_bytes: &[u8] = file_content
        .get(5..8)
        .ok_or("File is too short to contain a PDF version")?;

    let version: &str = std::str::from_utf8(version_bytes)?;

    println!("PDF header detected");
    println!("File Size: {} bytes", file_content.len());
    println!("PDF Version: {}", version);

    Ok(())
}

pub fn run() {
    welcome();

    let file_path: PathBuf = get_user_input();

    let is_valid_pdf_file: bool = validate_file(&file_path);

    if is_valid_pdf_file {
        if let Err(error) = get_info(&file_path) {
            println!("Not a valid PDF: {error}");
            return;
        }
    } else {
        println!("Not a valid file")
    }
}
