fn hash(map: &Vec<Vec<char>>, row: i32, col: i32) -> bool {
    row >= 0 && col >= 0 && (row as usize) < map.len() && (col as usize) < map[row as usize].len() && map[row as usize][col as usize] == '#'
}

fn main() {
    let meow: Vec<Vec<char>> = include_str!("../input.txt").lines().map(|line| line.chars().collect()).collect();
    let rows = meow.len() as i32;
    let cols = meow[0].len() as i32;

    // part 1
    let mut count = 0;

    for i in 0..rows {
        for j in 0..cols {
            if !hash(&meow, i, j) { continue; }

            for k in (j + 1)..cols {
                if !hash(&meow, i, k) { continue; }

                let side = k - j;

                if hash(&meow, i + k - j, j) && hash(&meow, i + k - j, k) {
                    count += 1;
                }

            }
        }
    }

    dbg!(count);

    // part 2
    let mut count2 = 0;

    for i in 0..rows {
        for j in 0..cols {
            if !hash(&meow, i, j) { continue; }

            for a in 0..rows {
                for b in 1..cols {
                    if !hash(&meow, i + a, j + b) { continue; }

                    if hash(&meow, i + b, j - a) && hash(&meow, i + a + b, j - a + b) {
                        count2 += 1;
                    }
                }
            }
        }
    }

    dbg!(count2);
}
