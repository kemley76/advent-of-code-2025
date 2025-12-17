use std::path::Path;

mod day1;
mod day2;

fn main() {
    let solution = day2::solve(Path::new("data/day1.txt"));
    match solution {
        Err(e) => {
            println!("Error! {:?}", e)
        }
        _ => (),
    }
}
