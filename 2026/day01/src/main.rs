use std::collections::HashMap;
use std::env;
use std::fs;

fn main() {
    let file_path = env::args().nth(1).unwrap_or("example.txt".to_string());
    let mut counts: HashMap<u32, u32> = HashMap::new();

    println!("Using: {file_path}");

    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file.");

    for line in contents.lines() {
        let number: u32 = match line.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                eprintln!("Error Reading: {line:?}");
                continue;
            }
        };

        let count = counts.entry(number).or_insert(0);
        *count += 1;
    }
    let mut sorted: Vec<_> = counts.iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(a.1));

    let subset = &sorted[..3];
    println!("Top 3 Items: {:?}", subset);

    let product: u64 = u64::from(*subset[0].0) * u64::from(*subset[1].0) * u64::from(*subset[2].0);
    println!("Product 1: {:?}", product);

    let subset2 = &sorted[sorted.len() - 3..];
    println!("Bottom 3 Items: {:?}", subset2);

    let product2: u64 =
        u64::from(*subset2[0].0) * u64::from(*subset2[1].0) * u64::from(*subset2[2].0);
    println!("Product 2: {:?}", product2);
}
