use crate::{measure, read_input};

pub fn solve() {
    let input = read_input(4);

    let (answer, time) = measure(|| part1(&input));
    println!("Part 1: {answer} ({time:?})");

    let (answer, time) = measure(|| part2(&input));
    println!("Part 2: {answer} ({time:?})");
}

fn can_barcode_be_printed_with_length(barcode: &[u8], l: usize) -> bool {
    let mut pattern: Vec<u8> = vec![b'?'; l];

    for (i, &c) in barcode.iter().enumerate() {
        if c == b'?' {
            continue;
        }
        let pattern_char = &mut pattern[i % l];
        if *pattern_char == b'?' {
            *pattern_char = c;
        } else if *pattern_char != c {
            return false;
        }
    }
    true
}

fn shortest_length(barcode: &[u8]) -> usize {
    (1..=barcode.len())
        .find(|&l| can_barcode_be_printed_with_length(barcode, l))
        .unwrap_or(0)
}

fn part1(input: &str) -> i64 {
    input
        .lines()
        .map(|line| shortest_length(line.as_bytes()))
        .sum::<usize>() as i64
}

fn part2(input: &str) -> i64 {
    let barcode: String = input.lines().collect();
    shortest_length(barcode.as_bytes()) as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_P1: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    const EXAMPLE_P2: &str = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE_P1), 16);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE_P2), 16);
    }
}
