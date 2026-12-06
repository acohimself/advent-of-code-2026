use std::collections::HashMap;

use crate::{measure, read_input};

pub fn solve() {
    let input = read_input(6);

    let (answer, time) = measure(|| part1(&input));
    println!("Part 1: {answer} ({time:?})");

    let (answer, time) = measure(|| part2(&input));
    println!("Part 2: {answer} ({time:?})");
}

type Nodes = HashMap<u32, Vec<u32>>;

fn parse(input: &str) -> Nodes {
    let mut nodes: Nodes = HashMap::new();
    for line in input.lines() {
        let (x, ys) = line.split_once('-').expect("malformed line");
        let x = x.parse().unwrap();
        for y in ys.split(',') {
            add_edge(&mut nodes, x, y.parse().unwrap());
        }
    }
    nodes
}

fn remove_node(nodes: &mut Nodes, v: u32) {
    if let Some(neighbors) = nodes.remove(&v) {
        for neighbor in neighbors {
            if let Some(list) = nodes.get_mut(&neighbor) {
                list.retain(|&x| x != v);
            }
        }
    }
}

fn add_edge(nodes: &mut Nodes, v1: u32, v2: u32) {
    nodes.entry(v1).or_default().push(v2);
    nodes.entry(v2).or_default().push(v1);
}

fn peel(mut nodes: Nodes) -> Nodes {
    let border: Vec<u32> = nodes
        .iter()
        .filter(|(_, l)| l.len() < 4)
        .map(|(&k, _)| k)
        .collect();
    for b in border {
        remove_node(&mut nodes, b);
    }
    nodes
}

fn part1(input: &str) -> i64 {
    let mut nodes = parse(input);
    while nodes.len() > 1 {
        nodes = peel(nodes);
    }

    *nodes.keys().next().unwrap() as i64
}

fn part2(input: &str) -> i64 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 6);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
