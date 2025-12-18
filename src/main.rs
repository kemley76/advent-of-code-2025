use std::path::Path;

mod day1;
mod day2;
mod day3;

fn main() {
    let solution = day3::solve(Path::new("data/day3.txt"));
    match solution {
        Err(e) => {
            println!("Error! {:?}", e)
        }
        _ => (),
    }
}
