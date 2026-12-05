mod day1;
mod day2;
mod day3;

mod day4;
use std::fs::read_to_string;

use day1::run_day1;
use day2::run_day2;
use day3::run_day3;
use day4::run_day4;

fn main() -> std::io::Result<()> {
    let input_day1 = read_file("src/day1/input.txt");
    let input_day2 = read_file("src/day2/input.txt");
    let input_day3 = read_file("src/day3/input.txt");
    let input_day4 = read_file("src/day4/input.txt");

    println!("\n============ DAY 1 ============\n");
    run_day1(&input_day1);

    println!("\n============ DAY 2 ============\n");
    run_day2(&input_day2);

    println!("\n============ DAY 3 ============\n");
    run_day3(&input_day3);

    println!("\n============ DAY 4 ============\n");
    run_day4(&input_day4);

    Ok(())
}

fn read_file(path: &str) -> String {
    read_to_string(path).unwrap().trim().to_string()
}
