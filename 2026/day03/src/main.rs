fn main() {
    let contents = common::read_file();

    let grid: Vec<Vec<char>> = contents.lines().map(|a| a.chars().collect()).collect();

    let y_len = grid.len();
    let x_len = grid[0].len();
    let mut count1 = 0;

    for x in 0..x_len {
        for y in 0..y_len {
            if grid[y][x] == '#' {
                for length in 1..(x_len - x).min(y_len - y) {
                    if grid[y + length][x] == '#'
                        && grid[y][x + length] == '#'
                        && grid[y + length][x + length] == '#'
                    {
                        count1 += 1;
                    }
                }
            }
        }
    }
    println! {"Squares strict: {:?}", count1}

    let mut count2 = 0;
    for x in 0..x_len {
        for y in 0..y_len {
            for length in 1..(x_len - x).min(y_len - y) {
                for step in 0..length {
                    if grid[y][x + step] == '#'
                        && grid[y + step][x + length] == '#'
                        && grid[y + length][x + length - step] == '#'
                        && grid[y + length - step][x] == '#'
                    {
                        count2 += 1;
                    }
                }
            }
        }
    }
    println! {"Squares with rotation: {:?}", count2}
}
