fn main() {
    let raw = adventofcode::input(3);
    let input = raw.trim();
    println!("Part 1 squares: {}", part1(input));
    println!("Part 2 squares: {}", part2(input));
}

fn squares_with_top_left_at(flat: &[char], length: usize, i: usize) -> usize {
    if flat[i] != '#' {
        return 0;
    }

    let column = i % length;
    let row = i / length;
    let max_size = (length - column).min(length - row); // stay inside the map

    (1..max_size)
        .filter(|&n| {
            flat[i + n] == '#'                      // n to the right
                && flat[i + n * length] == '#'      // n below
                && flat[i + n * length + n] == '#'  // n below and n to the right
        })
        .count()
}

fn part1(input: &str) -> usize {
    let flat: Vec<char> = input.chars().filter(|&c| c != '\n').collect();
    let length = flat.len().isqrt(); // Width is the same

    (0..flat.len())
        .map(|i| squares_with_top_left_at(&flat, length, i))
        .sum()
}


fn squares_any_angle_at(flat: &[char], length: usize, i: usize) -> usize {
    if flat[i] != '#' {
        return 0;
    }
    let n: i64 = length as i64;
    let (x, y) = ((i % length) as i64, (i / length) as i64);
    
    let is_tree = |x: i64, y: i64| {
        x >= 0 && y >= 0 && x < n && y < n && flat[(y * n + x) as usize] == '#'
    };

    let mut count = 0;
    for dx in 1..n {
        for dy in 0..n {
            if is_tree(x + dx, y + dy)                // B
                && is_tree(x - dy, y + dx)            // D
                && is_tree(x + dx - dy, y + dy + dx)  // C
            {
                count += 1;
            }
        }
    }
    count
}

fn part2(input: &str) -> usize {
    let flat: Vec<char> = input.chars().filter(|&c| c != '\n').collect();
    let length = flat.len().isqrt(); // Width is the same

    (0..flat.len())
        .map(|i| squares_any_angle_at(&flat, length, i))
        .sum()
}

