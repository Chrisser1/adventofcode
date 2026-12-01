use std::collections::HashMap;

fn main() {
    let input = adventofcode::input(1);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn by_frequency(input: &str) -> Vec<i64> {
    let mut counts: HashMap<i64, usize> = HashMap::new();
    for line in input.lines() {
        *counts.entry(line.trim().parse().unwrap()).or_default() += 1;
    }
    let mut sorted: Vec<(i64, usize)> = counts.into_iter().collect();
    sorted.sort_by_key(|&(_, count)| std::cmp::Reverse(count));
    sorted.into_iter().map(|(v, _)| v).collect()
}

fn part1(input: &str) -> i64 {
    by_frequency(input).iter().take(3).product()
}

fn part2(input: &str) -> i64 {
    by_frequency(input).iter().rev().take(3).product()
}
