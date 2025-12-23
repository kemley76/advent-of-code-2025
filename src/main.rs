use std::path::Path;

mod day1;
mod day2;
mod day3;
mod day4;
mod day5;
mod day6;
mod day7;
mod day8;
mod day9;

fn main() {
    let solution = day9::solve(Path::new("data/day9.txt"));
    match solution {
        Err(e) => {
            println!("Error! {:?}", e)
        }
        _ => (),
    }
}
