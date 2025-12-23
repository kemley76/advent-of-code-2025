use std::{
    collections::{HashMap, HashSet},
    error::Error,
    fs::File,
    io::Read,
    path::Path,
};

#[allow(dead_code)]
pub fn solve(path: &Path) -> Result<(), Box<dyn Error>> {
    // Open and read file
    let mut file = File::open(path)?;
    let mut s = String::new();
    file.read_to_string(&mut s)?;

    let mut lines = s.lines();
    let first = lines.next().unwrap();
    let remaining: Vec<&str> = lines.collect();

    let split_count = count_splits(first.find('S').unwrap(), &remaining);
    let reality_count = count_realities(first.find('S').unwrap(), &remaining, &mut HashMap::new());
    println!("Total Splits: {}", split_count);
    println!("Reality Count: {}", reality_count);

    return Ok(());
}

fn count_splits(idx: usize, grid: &Vec<&str>) -> u64 {
    let mut beams: HashSet<usize> = HashSet::new();
    beams.insert(idx);

    let mut split_count = 0;
    for l in grid.iter() {
        let mut new_beams: HashSet<usize> = HashSet::new();
        for b in beams.iter() {
            match (l.chars().nth(*b), *b) {
                (Some('.'), _) => {
                    new_beams.insert(*b);
                }
                (Some('^'), 0) => {
                    split_count += 1;
                    new_beams.insert(1);
                }
                (Some('^'), _) if *b == l.len() - 1 => {
                    split_count += 1;
                    new_beams.insert(b - 1);
                }
                (Some('^'), _) => {
                    split_count += 1;
                    new_beams.insert(b - 1);
                    new_beams.insert(b + 1);
                }
                _ => panic!("unknown"),
            };
        }
        beams = new_beams;
    }
    split_count
}

fn count_realities(idx: usize, grid: &[&str], memo: &mut HashMap<(usize, usize), u64>) -> u64 {
    if let Some(count) = memo.get(&(idx, grid.len())) {
        return *count;
    }
    if grid.len() == 0 {
        return 1;
    }
    let mut split_count = 0;
    let ([current], next) = grid.split_at(1) else {
        return 1;
    };
    match (current.chars().nth(idx), idx) {
        (Some('.'), _) => {
            split_count += count_realities(idx, next, memo);
        }
        (Some('^'), 0) => {
            split_count += count_realities(1, next, memo);
        }
        (Some('^'), _) if idx == current.len() - 1 => {
            split_count += count_realities(idx - 1, next, memo);
        }
        (Some('^'), _) => {
            split_count += count_realities(idx + 1, next, memo);
            split_count += count_realities(idx - 1, next, memo);
        }
        _ => panic!("unknown"),
    };
    memo.insert((idx, grid.len()), split_count);
    split_count
}
