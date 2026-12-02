use std::{collections::HashMap, fmt::Write};

const ORDER: &str = "roygbv";

fn main() {
    let input = adventofcode::input(2).trim().to_string();
    let program = format!("r{input}");
    let part2_string = part2(&input);
    println!("Part 1: {}", part1(&program));
    println!("Part 2: {}", part1(&part2_string));
}

fn distance(a: char, b: char) -> usize {
    if a == b { 
        6
    } else {
        let from = ORDER.find(a).unwrap();
        let to = ORDER.find(b).unwrap();
        (to + 6 - from) % 6  
    }
}

fn part1(input: &str) -> usize {
    let c: Vec<char> = input.chars().collect();
    c.windows(2)
    .map(|w| distance(w[0], w[1])).sum()
}

fn part2(input: &str) -> String {
    let mut counts: HashMap<char, usize> = HashMap::new();
    input.chars().for_each(|c| *counts.entry(c).or_default() += 1);

    let mut result = String::new();
    let mut current_char = 'r';
    result.write_char(current_char).unwrap();

    for _ in 0..input.len() {
        let max = counts.iter()
            .filter(|&(_,&n)| n > 0)
            .map(|(&c, _)| c)
            .max_by_key(|&c| distance(current_char, c))
            .unwrap();
        
        current_char = max;

        *counts.get_mut(&max).unwrap() -= 1;
        result.write_char(max).unwrap();
    }

    return result;
}