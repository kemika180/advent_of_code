use std::env;
use std::fs;

pub fn read_file() -> String {
    let file_path = env::args().nth(1).unwrap_or("example.txt".to_string());

    println!("Using: {file_path}");

    fs::read_to_string(file_path).expect("Should have been able to read the file.")
}
