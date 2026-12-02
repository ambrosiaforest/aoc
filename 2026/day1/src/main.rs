use std::io::{self, Read};

fn main() {
    let stdin = io::stdin();
    let mut input = Vec::new();
    io::stdin().lock().read_to_end(&mut input).unwrap();

    let mut meow = vec![0u32; 1000];

    let mut n: usize = 0;
    let mut gwar = false;
    for &b in &input {
        if b.is_ascii_digit() {
            n = n * 10 + (b - b'0') as usize;
            gwar = true;
        } else if gwar {
            meow[n] += 1;
            n = 0;
            gwar = false;
        }
    }

    let mut max = [(0usize, 0u32); 3];
    let mut min = [(0usize, u32::MAX); 3];

    for (value, &count) in meow.iter().enumerate() {
        if count == 0 {continue;}
        if count > max[0].1 {
            max[2] = max[1];
            max[1] = max[0];
            max[0] = (value, count);
        } else if count > max[1].1 {
            max[2] = max[1];
            max[1] = (value, count);
        } else if count > max[2].1 {
            max[2] = (value, count);
        }

        if count < min[0].1 {
            min[2] = min[1];
            min[1] = min[0];
            min[0] = (value, count);
        } else if count < min[1].1 {
            min[2] = min[1];
            min[1] = (value, count);
        } else if count < min[2].1 {
            min[2] = (value, count);
        }
    }

    println!("max: {}", max[0].0 * max[1].0 * max[2].0);
    println!("min: {}", min[0].0 * min[1].0 * min[2].0);
}
