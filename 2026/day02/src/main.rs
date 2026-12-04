fn main() {
    let contents = common::read_file();

    println!("Contents: {contents}");

    for line in contents.lines() {
        let mut i = 0;
        let mut distance = 0;

        for character in line.chars() {
            let mut t = "roygbv".find(character).expect("Character didn't match.");
            if t <= i {
                t += 6;
            }
            distance += t;
            distance -= i;
            i = "roygbv".find(character).expect("Character didn't match.");
        }
        println!("Distance: {}", distance);
    }
}
