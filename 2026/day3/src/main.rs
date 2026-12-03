fn hash(meow: &[Vec<char>], row: i32, col: i32) -> bool {
    row >= 0
        && col >= 0
        && (row as usize) < meow.len()
        && (col as usize) < meow[row as usize].len()
        && meow[row as usize][col as usize] == '#'
}

fn count_squares(meow: &[Vec<char>], rotate: bool) -> usize {
    let rows = meow.len() as i32;
    let cols = meow[0].len() as i32;

    let mut count = 0;

    for i in 0..rows {
        for j in 0..cols {
            if !hash(&meow, i, j) {
                continue;
            }

            for r in 0..if rotate { rows } else { 1 } {
                for k in 1..cols {
                    if !hash(&meow, i + r, j + k) {
                        continue;
                    }

                    if hash(&meow, i + k, j - r) && hash(&meow, i + r + k, j - r + k) {
                        count += 1;
                    }
                }
            }
        }
    }

    count
}

fn main() {
    let meow: Vec<Vec<char>> = include_str!("../input.txt")
        .lines()
        .map(|line| line.chars().collect())
        .collect();

    let part1 = count_squares(&meow, false);
    let part2 = count_squares(&meow, true);

    dbg!((part1, part2));
}
