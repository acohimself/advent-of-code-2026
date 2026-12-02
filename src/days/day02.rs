use crate::{measure, read_input};

pub fn solve() {
    let input = read_input(2);

    let (answer, time) = measure(|| part1(&input));
    println!("Part 1: {answer} ({time:?})");

    let (answer, time) = measure(|| part2(&input));
    println!("Part 2: {answer} ({time:?})");
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
// ordered by declaration order
// order used for p2 to maximize distance
enum WayPoint {
    R,
    V,
    B,
    G,
    Y,
    O,
}

impl TryFrom<char> for WayPoint {
    type Error = String;
    fn try_from(c: char) -> Result<Self, Self::Error> {
        Ok(match c {
            'r' => WayPoint::R,
            'o' => WayPoint::O,
            'y' => WayPoint::Y,
            'g' => WayPoint::G,
            'b' => WayPoint::B,
            'v' => WayPoint::V,
            _ => return Err(format!("unknown waypoint: {c:?}")),
        })
    }
}

impl WayPoint {
    fn to_index(self) -> i8 {
        match self {
            WayPoint::R => 0,
            WayPoint::O => 1,
            WayPoint::Y => 2,
            WayPoint::G => 3,
            WayPoint::B => 4,
            WayPoint::V => 5,
        }
    }
}

fn parse(input: &str) -> Vec<WayPoint> {
    input
        .chars()
        .map(|c| WayPoint::try_from(c).unwrap())
        .collect()
}

fn walk(wps: &[WayPoint]) -> i64 {
    wps.iter().map(|wp| wp.to_index()).fold(0, |a: i64, n| {
        let state = (a % 6) as i8;
        if state == n {
            a + 6
        } else {
            a + i64::from((n - state).rem_euclid(6))
        }
    })
}

fn part1(input: &str) -> i64 {
    walk(&parse(input))
}

fn part2(input: &str) -> i64 {
    let mut wps: Vec<WayPoint> = parse(input);
    wps.sort();
    walk(&wps)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_1: &str = "obbvb";
    const EXAMPLE_2: &str = "roygbv";
    const EXAMPLE_3: &str = "vbgyor";
    const EXAMPLE_4: &str = "vvvvvv";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE_1), 16);
        assert_eq!(part1(EXAMPLE_2), 11);
        assert_eq!(part1(EXAMPLE_3), 30);
        assert_eq!(part1(EXAMPLE_4), 35);
    }

    const EXAMPLE_5: &str = "rybryb"; //rrbbyy
    const EXAMPLE_6: &str = "vrvbvg"; //rvvvbg
    const EXAMPLE_7: &str = "groovyyoyo"; //rvgyyyoooo
    const EXAMPLE_8: &str = "roygbvroygbvroygbv";

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE_5), 32);
        assert_eq!(part2(EXAMPLE_6), 33);
        assert_eq!(part2(EXAMPLE_7), 55);
        assert_eq!(part2(EXAMPLE_8), 103);
    }
}
