use std::path::Path;

mod day1;
mod day2;
mod day3;
mod day4;
mod day5;
mod day6;
mod day7;

fn main() {
    let solution = day7::solve(Path::new("data/day7.txt"));
    match solution {
        Err(e) => {
            println!("Error! {:?}", e)
        }
        _ => (),
    }
}
