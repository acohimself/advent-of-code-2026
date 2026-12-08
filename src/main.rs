use aoc::{days, LAST_DAY};
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        println!("Usage: cargo run <day>");
        println!("Example: cargo run 1");
        return;
    }

    let day = match args[1].parse::<u8>() {
        Ok(day) if (1..=LAST_DAY).contains(&day) => day,
        _ => {
            println!("Day must be a number between 1 and {}", LAST_DAY);
            return;
        }
    };

    println!("Running Day {}", day);
    println!("---");

    match day {
        1 => days::day01::solve(),
        // Add more days here as you implement them
        2 => days::day02::solve(),
        3 => days::day03::solve(),
        4 => days::day04::solve(),
        5 => days::day05::solve(),
        6 => days::day06::solve(),
        7 => days::day07::solve(),
        _ => println!("Day {} not yet implemented", day),
    }
}
