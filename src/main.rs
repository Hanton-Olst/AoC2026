mod day1;
mod day2;

use std::fs::read_to_string;

use day1::run_day1;
use day2::run_day2;

fn main() -> std::io::Result<()> {
    let input_day1 = read_file("src/day1/input.txt");
    let input_day2 = read_file("src/day2/input.txt");

    println!("\n============ DAY 1 ============\n");
    run_day1(input_day1);

    println!("\n============ DAY 2 ============\n");
    run_day2(input_day2);

    Ok(())
}

fn read_file(path: &str) -> String {
    read_to_string(path).unwrap().trim().to_string()
}
