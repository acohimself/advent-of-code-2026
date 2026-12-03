use crate::{Grid, measure, read_input};

pub fn solve() {
    let input = read_input(3);

    let (answer, time) = measure(|| part1(&input));
    println!("Part 1: {answer} ({time:?})");

    let (answer, time) = measure(|| part2(&input));
    println!("Part 2: {answer} ({time:?})");
}

fn count_straight_squares_from((x, y): (usize, usize), forest: &Grid<char>) -> i64 {
    let is_tree = |x, y| forest.get(x, y) == Some(&'#');

    if !is_tree(x, y) {
        return 0;
    }

    let mut square_count = 0;
    for dx in 1..forest.width - x {
        if is_tree(x + dx, y) && is_tree(x, y + dx) && is_tree(x + dx, y + dx) {
            square_count += 1;
        }
    }
    square_count
}

fn count_all_squares_from((x, y): (usize, usize), forest: &Grid<char>) -> i64 {
    let is_tree = |x, y| forest.get(x, y) == Some(&'#');

    if !is_tree(x, y) {
        return 0;
    }

    let mut square_count = 0;

    for dx in 1..forest.width - x {
        for dy in 0..=x {
            if is_tree(x + dx, y + dy)
                && is_tree(x - dy, y + dx)
                && is_tree(x + dx - dy, y + dx + dy)
            {
                square_count += 1;
            }
        }
    }

    square_count
}

fn part1(input: &str) -> i64 {
    let forest = Grid::parse(input);
    let mut square_count = 0;

    for x in 0..forest.width - 1 {
        for y in 0..forest.height - 1 {
            square_count += count_straight_squares_from((x, y), &forest);
        }
    }

    square_count
}

fn part2(input: &str) -> i64 {
    let forest = Grid::parse(input);
    let mut square_count = 0;

    for x in 0..forest.width - 1 {
        for y in 0..forest.height - 1 {
            square_count += count_all_squares_from((x, y), &forest);
        }
    }

    square_count
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "#.#.#
.....
#.#.#
.....
#.#.#";

    const S2_5: &str = "#.###
.##.#
##.##
.#.#.
.##.#";

    const S2_196: &str = "#######
#######
#######
#######
#######
#######
#######";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 5);
    }
    #[test]
    fn test_part2() {
        assert_eq!(part2(S2_5), 5);
        assert_eq!(part2(S2_196), 196);
    }
}
