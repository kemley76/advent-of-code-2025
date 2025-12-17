use std::{error::Error, fs::File, io::Read, path::Path};

#[allow(dead_code)]
pub fn solve(path: &Path) -> Result<(), Box<dyn Error>> {
    // Open and read file
    let mut file = File::open(path)?;
    let mut s = String::new();
    file.read_to_string(&mut s)?;

    let mut landed_count = 0; // Part 1
    let mut passed_count = 0; // Part 2
    let mut pos = 50;
    for l in s.lines() {
        let clicks: i32 = l.get(1..).unwrap().parse()?;

        match l.chars().nth(0) {
            Some('R') => {
                passed_count += (pos + clicks).abs() / 100;
                pos = (pos + clicks).rem_euclid(100);
            }
            Some('L') => {
                if clicks >= pos {
                    passed_count += (pos - clicks).abs() / 100;
                    if pos != 0 {
                        passed_count += 1;
                    }
                }
                pos = (pos - clicks).rem_euclid(100);
            }
            _ => return Err(format!("Invalid input line: {}", l).into()),
        }
        if pos == 0 {
            landed_count += 1
        }
    }
    println!("Part 1 count: {}", landed_count);
    println!("Part 2 count: {}", passed_count);

    return Ok(());
}
