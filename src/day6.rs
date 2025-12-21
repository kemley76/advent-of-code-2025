use std::{error::Error, fs::File, io::Read, path::Path};

#[allow(dead_code)]
pub fn solve(path: &Path) -> Result<(), Box<dyn Error>> {
    // Open and read file
    let mut file = File::open(path)?;
    let mut s = String::new();
    file.read_to_string(&mut s)?;

    let mut lines = s.lines();
    let ops: Vec<&str> = lines.next_back().unwrap().split_whitespace().collect();
    let mut state: Vec<u64> = ops
        .clone()
        .into_iter()
        .map(|op| match op {
            "+" => 0,
            "*" => 1,
            _ => panic!("what"),
        })
        .collect();
    for l in lines {
        let nums: Vec<u64> = l.split_whitespace().map(|n| n.parse()).flatten().collect();
        state = nums
            .iter()
            .enumerate()
            .map(|(i, val)| match (ops.get(i), state.get(i)) {
                (Some(&"+"), Some(state_val)) => val + state_val,
                (Some(&"*"), Some(state_val)) => val * state_val,
                _ => 0,
            })
            .collect();
        //println!("l {:?}", nums);
    }
    let total: u64 = state.into_iter().sum();
    println!("Total: {}", total);

    return Ok(());
}
