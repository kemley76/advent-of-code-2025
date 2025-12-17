use std::{error::Error, fs::File, io::Read, path::Path};

#[allow(dead_code)]
pub fn solve(path: &Path) -> Result<(), Box<dyn Error>> {
    // Open and read file
    let mut file = File::open(path)?;
    let mut s = String::new();
    file.read_to_string(&mut s)?;

    let mut total = 0;
    let mut total_half = 0;
    for range in s.split(",") {
        let (min, max) = range
            .split_once("-")
            .ok_or(format!("Unable to parse range: {}", range))?;
        let (a, b) = sum_invalid(min.parse().unwrap(), max.trim_end().parse().unwrap());
        total += a;
        total_half += b;
    }
    println!("total {}", total);
    println!("total half {}", total_half);

    return Ok(());
}

fn sum_invalid(min: u64, max: u64) -> (u64, u64) {
    let mut total = 0;
    let mut total_half = 0;
    for i in min..=max {
        let s = i.to_string();
        for chunk_size in (1..=s.len() / 2).rev() {
            if s.len() % chunk_size != 0 {
                continue;
            }
            let count = s
                .chars()
                .enumerate()
                .all(|(i, c)| c == s.chars().nth(i % chunk_size).unwrap());
            if count {
                println!("Found: {}", i);
                total += i;
                if s.len() / chunk_size == 2 {
                    total_half += i
                }
                break;
            }
        }
    }
    (total, total_half)
}
