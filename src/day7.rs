use std::{collections::HashSet, error::Error, fs::File, io::Read, path::Path};

#[allow(dead_code)]
pub fn solve(path: &Path) -> Result<(), Box<dyn Error>> {
    // Open and read file
    let mut file = File::open(path)?;
    let mut s = String::new();
    file.read_to_string(&mut s)?;

    let mut lines = s.lines();
    let first = lines.next().unwrap();
    let mut beams: HashSet<usize> = HashSet::new();
    beams.insert(first.find('S').unwrap());

    let mut split_count = 0;
    for l in lines {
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

    println!("Total: {}", split_count);

    return Ok(());
}
