use std::path::Path;

mod day1;
mod day2;
mod day3;
mod day4;
mod day5;

fn main() {
    let solution = day5::solve(Path::new("data/day5.txt"));
    match solution {
        Err(e) => {
            println!("Error! {:?}", e)
        }
        _ => (),
    }
}
