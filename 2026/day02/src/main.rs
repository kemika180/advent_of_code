fn run(instructions: &[char]) -> usize {
    let mut distance = 0;
    let mut i = 0;
    for character in instructions {
        let mut t = "roygbv".find(*character).expect("Character didn't match.");
        if t <= i {
            t += 6;
        }
        distance += t;
        distance -= i;
        i = "roygbv".find(*character).expect("Character didn't match.");
    }
    distance
}

fn main() {
    let contents = common::read_file();

    for line in contents.lines() {
        let mut instructions: Vec<char> = line.chars().collect();

        println!(
            "Instructions: {:?}",
            instructions.iter().collect::<String>()
        );
        let distance1 = run(&instructions);
        println!("Distance 1: {}", distance1);

        instructions.sort_by_key(|a| "rvbgyo".find(*a).expect("Character didn't match."));
        println!(
            "Instructions: {:?}",
            instructions.iter().collect::<String>()
        );
        let distance2 = run(&instructions);
        println!("Distance 2: {}", distance2);
    }
}
