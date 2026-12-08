use std::collections::HashMap;

use crate::{measure, read_input};

pub fn solve() {
    let input = read_input(7);

    let ((x, y), time) = measure(|| part1(&input));
    println!("Part 1: {x}, {y} ({time:?})");

    let ((x, y), time) = measure(|| part2(&input));
    println!("Part 2: {x}, {y} ({time:?})");
}

#[derive(Debug)]
enum Instruction<'a> {
    At { x: i32, y: i32 },
    From { x: i32, y: i32, p: &'a str },
    Between { p1: &'a str, p2: &'a str },
}

fn parse(location_instructions: &str) -> HashMap<&str, Instruction<'_>> {
    let mut instructions: HashMap<&str, Instruction> = HashMap::new();
    for line in location_instructions.lines() {
        let (location, rest) = line.split_once(" is ").unwrap();
        if let Some(coords) = rest.strip_prefix("at ") {
            let (x, y) = coords.split_once(',').unwrap();
            instructions.insert(
                location,
                Instruction::At {
                    x: x.parse().unwrap(),
                    y: y.parse().unwrap(),
                },
            );
        } else if let Some(points) = rest.strip_prefix("between ") {
            let (p1, p2) = points.split_once(" and ").unwrap();
            instructions.insert(location, Instruction::Between { p1, p2 });
        } else if let Some((coords, point)) = rest.split_once(" from ") {
            let (x, y) = coords.split_once(',').unwrap();
            instructions.insert(
                location,
                Instruction::From {
                    x: x.parse().unwrap(),
                    y: y.parse().unwrap(),
                    p: point,
                },
            );
        } else {
            panic!("bad line: {line}")
        }
    }
    instructions
}

fn find_position_for(
    search: &str,
    location_instructions: &HashMap<&str, Instruction<'_>>,
) -> (i32, i32) {
    match location_instructions.get(search) {
        Some(Instruction::At { x, y }) => (*x, *y),
        Some(Instruction::From { x, y, p }) => {
            let (p_x, p_y) = find_position_for(p, location_instructions);
            (p_x + x, p_y + y)
        }
        Some(Instruction::Between { p1, p2 }) => {
            let (p1_x, p1_y) = find_position_for(p1, location_instructions);
            let (p2_x, p2_y) = find_position_for(p2, location_instructions);
            ((p1_x + p2_x) / 2, (p1_y + p2_y) / 2)
        }
        None => panic!("unknown location: {search}"),
    }
}

fn part1(input: &str) -> (i32, i32) {
    let location_instructions = parse(input);
    find_position_for("SHOVEL", &location_instructions)
}

fn part2(input: &str) -> (i32, i32) {
    (0, 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), (10185, 13797));
    }
}
