fn main() {
    let raw = adventofcode::input(4);
    let input = raw.trim();
    println!("Part 1: {}", count_barcodes_instructions(input));
    let rm_new_lines = input.replace("\n", "");
    println!("Part 2: {}", min_period(&rm_new_lines));
}

fn min_period(s: &str) -> usize {
    let n = s.len();
    // Try instruction lengths p = 1..=n; the first that works is the minimum
    (1..=n).find(|&p| {
        // seen[j] is the colour instruction j must print, '?' if not yet constrained
        let mut seen: Vec<char> = vec!['?'; p];
        // p is valid if no instruction must print two different colours
        s.chars().enumerate().all(|(i, c)| {
            if c == '?' {
                // Unreadable position: any colour is fine, so no constraint
                return true;
            }
            // Position i is printed by instruction i % p
            let k = &mut seen[i % p];
            if *k == '?' {
                // First known colour for this instruction: fix it to c
                *k = c;
                true
            } else {
                // Already fixed: c must agree with it, otherwise p fails
                *k == c
            }
        })
    }).unwrap()
}

fn count_barcodes_instructions(input: &str) -> usize {
    input
        .lines()
        .map(|l| {
            let p = min_period(l);
            p
        })
        .sum()
}