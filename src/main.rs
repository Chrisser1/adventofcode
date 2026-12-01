use std::{fs::File, io::{self, BufRead}};

fn choose_if_testing() -> bool {
    println!("Input 1 for test input, 2 for real input:");
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    match input.trim() {
        "1" => true,
        "2" => false,
        _ => {
            println!("Invalid input. Please enter '1' or '2'.");
            choose_if_testing()
        }
    }
}

fn main() {
    let testing: bool = choose_if_testing();
    let input = if testing {
        File::open("inputs/day1/test.txt").unwrap()
    } else {
        File::open("inputs/day1/final.txt").unwrap()
    };

    let values: Vec<i32> = io::BufReader::new(input)
        .lines()
        .map(|line| line.unwrap().parse::<i32>().expect("Failed to parse line as i32"))
        .collect();

    let occuriency = values.iter().fold(std::collections::HashMap::new(), |mut acc, &value| {
        *acc.entry(value).or_insert(0) += 1;
        acc
    });

    let mut occuriency_vec: Vec<(&i32, &i32)> = occuriency.iter().collect();
    occuriency_vec.sort_by(|a, b| b.1.cmp(a.1));

    let top3: Vec<i32> = occuriency_vec.iter().take(3).map(|&(&value, _)| value).collect();
    let top3_sum = top3.iter().fold(1, |acc, &x| acc * x);
    
    let last3: Vec<i32> = occuriency_vec.iter().rev().take(3).map(|&(&value, _)| value).collect();
    let last3_sum = last3.iter().fold(1, |acc, &x| acc * x);

    println!("Top 3 values and their counts: {:?}, Sum: {}", top3, top3_sum);
    println!("Last 3 values and their counts: {:?}, Sum: {}", last3, last3_sum);
}
