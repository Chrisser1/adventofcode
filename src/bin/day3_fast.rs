fn main() {
    let raw = adventofcode::input(3);
    let input = raw.trim();
    println!("Part 1 squares: {}", count_squares(input, false));
    println!("Part 2 squares: {}", count_squares(input, true));
}

fn count_squares(input: &str, any_angle: bool) -> usize {
    let flat: Vec<char> = input.chars().filter(|&c| c != '\n').collect();
    let length = flat.len().isqrt(); // Width is the same
    let n = length as i64;

    let trees: Vec<(i64, i64)> = (0..flat.len())
        .filter(|&i| flat[i] == '#')
        .map(|i| ((i % length) as i64, (i / length) as i64))
        .collect(); // For each tree get column, row

    let is_tree = |x: i64, y: i64| {
        x >= 0 && y >= 0 && x < n && y < n && flat[(y * n + x) as usize] == '#'
    };

    let mut count = 0;
    for (a, &(ax, ay)) in trees.iter().enumerate() {
        for &(bx, by) in &trees[a + 1..] {
            let (dx, dy) = (bx - ax, by - ay);
            if dx < 1 || (!any_angle && dy != 0) {
                continue;
            }
            if is_tree(ax - dy, ay + dx) && is_tree(bx - dy, by + dx) {
                count += 1;
            }
        }
    }
    count
}
