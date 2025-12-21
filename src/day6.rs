use std::{error::Error, fs::File, io::Read, path::Path};

#[allow(dead_code)]
pub fn solve(path: &Path) -> Result<(), Box<dyn Error>> {
    // Open and read file
    let mut file = File::open(path)?;
    let mut s = String::new();
    file.read_to_string(&mut s)?;

    let total = part1(&s);
    let total2 = part2(&s);
    println!("Total: {}", total);
    println!("Total 2: {}", total2);

    return Ok(());
}

fn part1(s: &String) -> u64 {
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
    }
    state.into_iter().sum()
}

fn part2(s: &String) -> u64 {
    let mut lines = s.lines();

    let last_line = lines.next_back().unwrap();
    let ops: Vec<&str> = last_line.split_whitespace().collect();
    let mut widths: Vec<usize> = Vec::new();
    let mut cur = 1;
    for c in last_line.chars().skip(1) {
        match c {
            ' ' => cur += 1,
            _ => {
                widths.push(cur);
                cur = 1;
            }
        }
    }
    widths.push(cur + 1);

    let mut problems: Vec<Vec<String>> = widths
        .iter()
        .map(|w| std::iter::repeat(String::new()).take(*w - 1).collect())
        .collect();
    for mut l in lines.map(|l| l.chars()) {
        for (prob_idx, width) in widths.iter().enumerate() {
            for (char_idx, char) in l.by_ref().take(*width).enumerate() {
                if char == ' ' {
                    continue;
                }
                let num: &mut String = problems
                    .get_mut(prob_idx)
                    .unwrap()
                    .get_mut(char_idx)
                    .unwrap();
                num.push(char);
            }
        }
    }

    let problems: Vec<Vec<u64>> = problems
        .iter()
        .map(|problem| {
            problem
                .iter()
                .map(|num| num.parse::<u64>())
                .flatten()
                .collect()
        })
        .collect();

    ops.into_iter()
        .zip(problems)
        .map(|(op, nums): (&str, Vec<u64>)| match op {
            "*" => nums.iter().fold(1, |a, b| a * b),
            "+" => nums.iter().fold(0, |a, b| a + b),
            _ => panic!("Invalid op"),
        })
        .sum()
}
