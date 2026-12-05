fn shortest(meow: &str) -> usize {
    let chars: Vec<char> = meow.chars().collect();
    let n = chars.len();

    for i in 1..=n {
        let mut gwar = vec!['?'; i];
        let is_match = chars.iter().enumerate().all(|(j, &c)| {
            if c == '?' {
                return true;
            }
            let pattern = &mut gwar[j % i];
            if *pattern == '?' {
                *pattern = c;
                return true;
            } else {
                *pattern == c
            }

        });

        if is_match {
            return i;
        }
    }
    0
}

fn one(meow: &str) -> usize {
    meow.lines().map(shortest).sum()
}

fn main() {
    let meow = include_str!("../input.txt");
    let combined = meow.lines().collect::<String>();

    let part1 = one(meow);
    let part2 = shortest(&combined);
    dbg!(part1);
    dbg!(part2);
}
