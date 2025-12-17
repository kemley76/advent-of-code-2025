use std::{error::Error, fs::File, io::Read, path::Path};

#[allow(dead_code)]
pub fn solve(path: &Path) -> Result<(), Box<dyn Error>> {
    // Open and read file
    let mut file = File::open(path)?;
    let mut s = String::new();
    file.read_to_string(&mut s)?;

    let mut total = 0;
    for range in s.split(",") {
        //println!("Part {}", part);
        let (min, max) = range
            .split_once("-")
            .ok_or(format!("Unable to parse range: {}", range))?;
        total += sum_invalid(min.parse().unwrap(), max.trim_end().parse().unwrap());
        //let min: i32 = min.parse()?;
        //let max: i32 = max.trim_end().parse()?;
    }
    println!("total {}", total);

    return Ok(());
}

fn sum_invalid(min: u64, max: u64) -> u64 {
    //println!("Checking {} {}", min, max);
    if min > max {
        return 0;
    }
    let mut total = 0;
    let mut prefix: u64;
    let min_dig = min.to_string().len();
    let max_dig = max.to_string().len();
    if min_dig != max_dig {
        println!("Here {} {} {} {}", min_dig, max_dig, min, max);
        total += sum_invalid(min, get_digits(min_dig) * 10 - 1);
        for i in min_dig + 1..max_dig {
            total += sum_invalid(get_digits(i), get_digits(i));
        }
        total += sum_invalid(get_digits(max_dig), max);
        return total;
    }

    let min_s: &str = &min.to_string();
    let prefix_len = if min_dig % 2 == 0 {
        prefix = min_s.get(..min_dig / 2).unwrap().parse().unwrap();
        min_dig / 2
    } else {
        return sum_invalid(get_digits(min_dig) * 10, max);
    };

    let exp = 10_u64.pow(prefix_len.try_into().unwrap());
    let mut cur = prefix * exp + prefix;
    while cur <= max {
        if cur >= min {
            total += cur;
        }
        println!("FOUND {}", cur);
        prefix += 1;
        cur = prefix * exp + prefix
    }

    total
}

fn get_digits(x: usize) -> u64 {
    10_u64.pow((x - 1) as u32)
}
