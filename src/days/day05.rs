use std::collections::HashSet;

use crate::{measure, read_input};

pub fn solve() {
    let input = read_input(5);

    let (answer, time) = measure(|| part1(&input));
    println!("Part 1: {answer} ({time:?})");

    let (answer, time) = measure(|| part2(&input));
    println!("Part 2: {answer} ({time:?})");
}

enum Button {
    Digit(u64),
    Multi(u64),
    Divide(u64),
    Replace { f: u64, t: u64 },
    Octal,
    Backspace,
}

impl Button {
    fn push(&self, current_value: u64) -> u64 {
        match self {
            Button::Digit(v) => {
                let digits = v.checked_ilog10().unwrap_or(0) + 1;
                current_value * 10u64.pow(digits) + v
            }
            Button::Multi(v) => current_value * v,
            Button::Divide(v) => current_value / v,
            Button::Replace { f, t } => current_value
                .to_string()
                .replace(&f.to_string(), &t.to_string())
                .parse()
                .unwrap(),
            Button::Octal => format!("{:o}", current_value).parse().unwrap(),
            Button::Backspace => current_value / 10,
        }
    }
}

fn parse(s: &str) -> Option<Button> {
    let inner = s.trim().strip_prefix('[')?.strip_suffix(']')?;
    match inner {
        "oct" => Some(Button::Octal),
        "bksp" => Some(Button::Backspace),
        _ => {
            if let Some(rest) = inner.strip_prefix('*') {
                Some(Button::Multi(rest.parse().ok()?))
            } else if let Some(rest) = inner.strip_prefix('/') {
                Some(Button::Divide(rest.parse().ok()?))
            } else if let Some((f, t)) = inner.split_once("->") {
                Some(Button::Replace {
                    f: f.parse().ok()?,
                    t: t.parse().ok()?,
                })
            } else {
                Some(Button::Digit(inner.parse().ok()?))
            }
        }
    }
}

fn parse_all(input: &str) -> Option<Vec<Button>> {
    input.split_whitespace().map(parse).collect()
}

fn part1(input: &str) -> u64 {
    let buttons = parse_all(input).expect("invalid button in input");
    let mut possible_values: HashSet<u64> = HashSet::new();

    for button1 in &buttons {
        for button2 in &buttons {
            for button3 in &buttons {
                possible_values.insert(button3.push(button2.push(button1.push(0))));
            }
        }
    }

    possible_values.iter().sum()
}

fn explore(v: u64, bs: &[Button], ps: &mut HashSet<u64>) {
    if v > 9999 || !ps.insert(v) {
        return;
    }
    for b in bs {
        explore(b.push(v), bs, ps);
    }
}

fn part2(input: &str) -> u64 {
    let buttons = parse_all(input).expect("invalid button in input");
    let mut possible_values: HashSet<u64> = HashSet::new();

    explore(0, &buttons, &mut possible_values);

    possible_values.iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 4268);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 35332647);
    }
}
