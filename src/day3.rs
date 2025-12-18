use std::{error::Error, fs::File, io::Read, path::Path};

#[allow(dead_code)]
pub fn solve(path: &Path) -> Result<(), Box<dyn Error>> {
    // Open and read file
    let mut file = File::open(path)?;
    let mut s = String::new();
    file.read_to_string(&mut s)?;
    let mut total2 = 0; // Part 1
    let mut total12 = 0; // Part 2
    for l in s.lines() {
        let joltages: Vec<u32> = l.chars().map(|c| c.to_digit(10)).flatten().collect();
        total2 += get_max_joltage(joltages.clone(), 2);
        total12 += get_max_joltage(joltages.clone(), 12);
    }

    println!("Part 1 Joltage: {}", total2);
    println!("Part 2 Joltage: {}", total12);
    return Ok(());
}

fn get_max_joltage(joltages: Vec<u32>, switches: u32) -> u64 {
    if switches == 0 {
        return 0;
    }

    let (best_idx, best_value): (usize, u64) = joltages
        .iter()
        .map(|&v| v as u64) // Clone the value so the borrow checker doesn't complain
        .take(joltages.len() - (switches - 1) as usize)
        .enumerate()
        .rev()
        .max_by_key(|a| a.1)
        .unwrap();
    if switches == 1 {
        return best_value;
    }

    let others = joltages.into_iter().skip(best_idx + 1).collect();
    best_value * 10_u64.pow(switches - 1) + get_max_joltage(others, switches - 1)
}
