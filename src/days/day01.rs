use crate::{measure, parse_numbers, read_input};
use std::collections::HashMap;

pub fn solve() {
    let input = read_input(1);

    let (answer, time) = measure(|| part1(&input));
    println!("Part 1: {answer} ({time:?})");

    let (answer, time) = measure(|| part2(&input));
    println!("Part 2: {answer} ({time:?})");
}

fn sorted_by_freq(ids: &[i64]) -> Vec<(i64, usize)> {
    let mut freq: HashMap<i64, usize> = HashMap::new();
    for &id in ids {
        *freq.entry(id).or_default() += 1;
    }

    let mut v: Vec<_> = freq.into_iter().collect();
    v.sort_by_key(|&(id, n)| (n, id));
    v
}

fn part1(input: &str) -> i64 {
    sorted_by_freq(&parse_numbers(input))
        .iter()
        .rev()
        .take(3)
        .map(|&(id, _)| id)
        .product()
}

fn part2(input: &str) -> i64 {
    sorted_by_freq(&parse_numbers(input))
        .iter()
        .take(3)
        .map(|&(id, _)| id)
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
