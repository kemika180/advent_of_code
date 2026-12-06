use std::collections::HashSet;

fn fits(sequence: &[char], size: usize) -> bool {
    let mut pattern = vec![None; size];

    for (index, &character) in sequence.iter().enumerate() {
        if character != '?' {
            match pattern[index % size] {
                None => pattern[index % size] = Some(character),
                Some(i) => {
                    if character != i {
                        return false;
                    }
                }
            }
        }
    }
    true
}

fn search(line: &str) -> usize {
    let sequence: Vec<char> = line.chars().collect();
    let mut colors: HashSet<char> = HashSet::new();
    let mut result = 0;
    for character in &sequence {
        if *character != '?' {
            colors.insert(*character);
        }
    }
    let minimum = colors.len().max(1);
    let maximum = sequence.len();
    for size in minimum..=maximum {
        if fits(&sequence, size) {
            result = size;
            break;
        }
    }
    result
}

fn main() {
    let contents = common::read_file();

    let mut result = 0;
    for line in contents.lines() {
        println!("Sequence: {:?}", line);
        let size = search(line);
        println! {"Size: {:?}", size};
        result += size;
    }
    println!("Total: {:?}", result);

    let oneline: String = contents.lines().flat_map(|a| a.chars()).collect();
    println!("Sequence: {:?}", oneline);
    let result2 = search(&oneline);
    println!("Total (one line):, {:?}", result2);
}
