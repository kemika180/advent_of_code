use std::env;
use std::fs;

// read a in a data file and convert it to a string block, defaults to "example.txt"
pub fn read_file() -> String {
    let file_path = env::args().nth(1).unwrap_or("example.txt".to_string());

    println!("Using: {file_path}");

    fs::read_to_string(file_path).expect("Should have been able to read the file.")
}

// convert a string block into a vector grid
pub fn to_grid(contents: String) -> Vec<Vec<char>> {
    contents.lines().map(|a| a.chars().collect()).collect()
}
