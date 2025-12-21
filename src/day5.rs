use std::{error::Error, fs::File, io::Read, path::Path};

#[derive(Debug, Clone, Copy)]
struct Range {
    min: u64,
    max: u64,
}

impl Range {
    fn contains(&self, id: u64) -> bool {
        return id >= self.min && id <= self.max;
    }

    fn count(&self) -> u64 {
        self.max - self.min + 1
    }

    fn combine(&self, other: &Range) -> Option<Range> {
        if self.contains(other.min)
            || self.contains(other.max)
            || other.contains(self.min)
            || other.contains(self.max)
        {
            Some(Range {
                min: self.min.min(other.min),
                max: self.max.max(other.max),
            })
        } else {
            None
        }
    }
}

#[allow(dead_code)]
pub fn solve(path: &Path) -> Result<(), Box<dyn Error>> {
    // Open and read file
    let mut file = File::open(path)?;
    let mut s = String::new();
    file.read_to_string(&mut s)?;

    let mut ranges: Vec<Range> = Vec::new();
    let mut ids: Vec<u64> = Vec::new();
    for l in s.lines() {
        if let Some((min, max)) = l.split_once("-") {
            ranges.push(Range {
                min: min.parse().unwrap(),
                max: max.parse().unwrap(),
            });
        } else if let Ok(id) = l.parse() {
            ids.push(id);
        }
    }
    let count = count_fresh(&ranges, ids);
    let total_count = count_total_fresh(&mut ranges);
    println!("Fresh Count: {}", count);
    println!("Total Count: {}", total_count);

    return Ok(());
}

fn count_fresh(ranges: &Vec<Range>, ids: Vec<u64>) -> usize {
    ids.into_iter()
        .filter(|id| ranges.iter().find(|range| range.contains(*id)).is_some())
        .count()
}

fn count_total_fresh(ranges: &mut Vec<Range>) -> u64 {
    ranges.sort_by_key(|r| r.min);
    let combined_ranges: Vec<Range> =
        ranges
            .iter()
            .fold(Vec::new(), |mut acc: Vec<Range>, r: &Range| {
                for x in &mut acc {
                    if let Some(a) = r.combine(x) {
                        *x = a;
                        return acc;
                    }
                }
                acc.push(*r);
                acc
            });
    combined_ranges.iter().map(|r: &Range| r.count()).sum()
}
