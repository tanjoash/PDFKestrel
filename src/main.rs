use std::io;
use std::path::Path;
use std::path::PathBuf;
use std::fs;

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

    io::stdin()
        .read_line(&mut path)
        .expect("Not a valid path");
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

fn get_info(file_path: &Path) {
    let file_content: Vec<u8> = match fs::read(file_path) {
        Ok(bytes) => bytes,
        Err(error) => {
            println!("Failed to read {error}");
            return;
        }
    };
    println!("PDF header detected: {:?}", file_content.starts_with(b"%PDF-"));
    println!("File Size: {} bytes", file_content.len());
    println!("PDF Version: {}", std::str::from_utf8(file_content.get(5..8).expect("Not pdf")).expect("Invalid UTF-8"))
}

fn main() {
    welcome();

    let file_path: PathBuf = get_user_input();

    let is_valid_pdf_file: bool = validate_file(&file_path);

    if is_valid_pdf_file {
        get_info(&file_path);
    } else {
        println!("Not a valid file")
    }
}
