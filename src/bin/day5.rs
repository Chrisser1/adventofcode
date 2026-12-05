use std::collections::HashSet;

use itertools::Itertools;

#[derive(Debug)]
enum Button {
    Append(String),
    Mul(u64),
    Div(u64),
    Replace(String, String),
    Oct,
    Bksp,
}

impl Button {
    fn parse(token: &str) -> Button {
        let s = token.trim_start_matches('[').trim_end_matches(']');

        match s {
            "oct" => Button::Oct,
            "bksp" => Button::Bksp,
            f if let Some(a) = f.strip_prefix('*') => 
                Button::Mul(a.parse().unwrap()),
            f if let Some(a) = f.strip_prefix('/') => 
                Button::Div(a.parse().unwrap()),
            f if let Some((a, b)) = f.split_once("->") => 
                Button::Replace(a.parse().unwrap(), b.parse().unwrap()),
            _ => Button::Append(s.to_string())
        }
    }    

    fn apply(&self, v: u64) -> u64 {
        self.try_apply(v).unwrap()
    }

    // None if the result doesn't fit in a u64 (too many digits)
    fn try_apply(&self, v: u64) -> Option<u64> {
        match self {
            Button::Append(a) => {
                if v == 0 { a.parse().ok() } else { format!("{v}{a}").parse().ok() }
            }
            Button::Mul(a) =>
                v.checked_mul(*a),
            Button::Div(a) =>
                Some(v / a),
            Button::Replace(a, b) =>
                v.to_string().replace(a.as_str(), b).parse().ok(),
            Button::Oct =>
                format!("{v:o}").parse().ok(),
            Button::Bksp =>
                Some(v / 10),
        }
    }
}


fn main() {
    let raw = adventofcode::input(5);
    let buttons: Vec<Button> = raw.split(" ")
        .map(|s| Button::parse(s.trim())).collect();
    println!("Part 1: {}", part1(&buttons));
    println!("Part 1 bfs: {}", part1_bfs(&buttons));
    println!("Part 2: {}", part2(&buttons));
}

fn part1(buttons: &Vec<Button>) -> u64 {
    let mut seen = HashSet::from([0u64]);
    for k in 1..=3 {
        for seq in std::iter::repeat_n(buttons.iter(), k).multi_cartesian_product() {
            seen.insert(seq.iter().fold(0, |v, b| b.apply(v)));
        }
    }
    seen.iter().sum()
}

fn part1_bfs(buttons: &Vec<Button>) -> u64 {
    let mut seen = HashSet::from([0u64]);
    let mut frontier = vec![0u64];
    for _ in 0..3 {
        let mut next_frontier = Vec::new();
        for &v in &frontier {
            for b in buttons {
                let next = b.apply(v);
                if seen.insert(next) {
                    next_frontier.push(next);
                }
            }
        }
        frontier = next_frontier;
    }
    seen.iter().sum()
}

fn part2(buttons: &Vec<Button>) -> u64 {
    let mut seen = HashSet::from([0u64]);
    let mut frontier = vec![0u64];
    while let Some(v) = frontier.pop() {
        for b in buttons {
            // A result over 4 digits (or too big for u64) means the button does nothing
            let next = b.try_apply(v).filter(|&n| n <= 9999).unwrap_or(v);
            if seen.insert(next) {   // true only if next was new
                frontier.push(next);
            }
        }
    }
    seen.iter().sum()
}