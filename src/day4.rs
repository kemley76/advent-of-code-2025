use std::{error::Error, fs::File, io::Read, path::Path};

const DIRS: [(i32, i32); 8] = [
    (1, 1),
    (1, 0),
    (1, -1),
    (0, 1),
    (0, -1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
];
#[allow(dead_code)]
pub fn solve(path: &Path) -> Result<(), Box<dyn Error>> {
    // Open and read file
    let mut file = File::open(path)?;
    let mut s = String::new();
    file.read_to_string(&mut s)?;

    let mut grid: Vec<Vec<bool>> = Vec::new();
    for l in s.lines() {
        grid.push(l.chars().map(|c| c == '@').collect());
    }
    let count = count_neighbors(&grid);
    let removed = remove_neighbors(&mut grid);
    println!("Count: {}", count);
    println!("Removed: {}", removed);

    return Ok(());
}

pub fn count_neighbors(grid: &Vec<Vec<bool>>) -> u32 {
    let mut total = 0;
    for y in 0..grid.len() {
        for x in 0..grid[y].len() {
            let mut neighbors = 0;
            if !grid.get(y).unwrap().get(x).unwrap() {
                continue;
            }
            for (dx, dy) in DIRS {
                if x as i32 + dx < 0 || y as i32 + dy < 0 {
                    continue;
                }
                neighbors += match grid.get((y as i32 + dy) as usize) {
                    Some(row) => match row.get((x as i32 + dx) as usize) {
                        Some(true) => 1,
                        _ => 0,
                    },
                    _ => 0,
                }
            }
            if neighbors < 4 {
                //println!("Found one at ({} {}) {}", x, y, neighbors);
                total += 1;
            }
        }
    }
    total
}

pub fn remove_neighbors(grid: &mut Vec<Vec<bool>>) -> u32 {
    let mut total_removed = 0;
    loop {
        let mut removed = 0;
        for y in 0..grid.len() {
            for x in 0..grid[y].len() {
                let mut neighbors = 0;
                if !grid.get(y).unwrap().get(x).unwrap() {
                    continue;
                }
                for (dx, dy) in DIRS {
                    if x as i32 + dx < 0 || y as i32 + dy < 0 {
                        continue;
                    }
                    neighbors += match grid.get((y as i32 + dy) as usize) {
                        Some(row) => match row.get((x as i32 + dx) as usize) {
                            Some(true) => 1,
                            _ => 0,
                        },
                        _ => 0,
                    }
                }
                if neighbors < 4 {
                    let a: &mut bool = grid.get_mut(y).unwrap().get_mut(x).unwrap();
                    *a = false;
                    //println!("Found one at ({} {}) {}", x, y, neighbors);
                    removed += 1;
                }
            }
        }
        if removed == 0 {
            break;
        }
        total_removed += removed
    }
    total_removed
}
