use std::path::Path;

mod day1;
mod day2;
mod day3;
mod day4;
mod day5;
mod day6;

fn main() {
    let solution = day6::solve(Path::new("data/day6.txt"));
    match solution {
        Err(e) => {
            println!("Error! {:?}", e)
        }
        _ => (),
    }
}
