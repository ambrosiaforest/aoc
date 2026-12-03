fn parse_char(c: char) -> usize {
    "roygbv".find(c).unwrap()
}

fn main() {
    let input = include_str!("../input.txt");

    let mut distance = 0;
    let mut prev = 0;
    let mut meow = [0usize; 6];

    for c in input.trim().chars() {
        let cur = parse_char(c);
        meow[cur] += 1;
        let step = (cur + 6 - prev) % 6;
        distance += if step == 0 { 6 } else { step };
        prev = cur;
    }

    println!("distance: {distance}");

    let mut prev2 = 0;
    let mut distance2 = 0;

    for i in [0, 5, 4, 3, 2, 1] {
        if meow[i] == 0 { continue; }
        let step = (i + 6 - prev2) % 6;
        let step = if step == 0 { 6 } else { step };
        distance2 += step + 6 * (meow[i] - 1);
        prev2 = i;

    }


    println!("longest: {distance2}")

}
