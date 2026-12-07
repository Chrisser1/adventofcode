use std::collections::{HashMap, HashSet};

fn main() {
    let raw = adventofcode::input(6);
    let input = raw.trim();
    println!("Part 1: {}", part1(input));
    println!("Part 2: {}", part2(input));
}

fn build_grid(input: &str) -> Vec<Vec<usize>> {
    let mut adj: HashMap<usize, HashSet<usize>> = HashMap::new();
    for line in input.lines() {
        let (from, tos) = line.split_once('-').unwrap();
        let from: usize = from.parse().unwrap();
        for to in tos.split(',') {
            let to: usize = to.parse().unwrap();
            adj.entry(from).or_default().insert(to);
            adj.entry(to).or_default().insert(from);
        }
    }
    let deg = |n: &usize| adj[n].len();
    let mut used = HashSet::new();
    
    let corner = *adj.keys().find(|n| deg(n) == 2).unwrap();
    let mut first_row = vec![corner];
    used.insert(corner);


    loop {
        let cur = *first_row.last().unwrap();
        let next = *adj[&cur].iter()
            .filter(|n| !used.contains(n))
            .min_by_key(|n| deg(n))
            .unwrap();
        first_row.push(next);
        used.insert(next);
        if deg(&next) == 2 { break; }
    }

    let width = first_row.len();
    let height = adj.len() / width;
    let mut grid = vec![first_row];
    for r in 1..height {
        let row = (0..width).map(|c| {
            let above = grid[r - 1][c];
            let below = *adj[&above].iter()
                .find(|n| !used.contains(n))
                .unwrap();
            used.insert(below);
            below
        }).collect();
        grid.push(row);
    }
    grid
}

fn part1(input: &str) -> usize {
    let grid = build_grid(input);
    let heigt = grid.len();
    let width = grid[0].len();
    return grid[heigt / 2][width / 2];
}

fn rotate(grid: &[Vec<usize>]) -> Vec<Vec<usize>> {
    let (h, w) = (grid.len(), grid[0].len());
    (0..w).map(|r| (0..h).map(|c| grid[h - 1 - c][r]).collect()).collect()
}

fn flip(grid: &[Vec<usize>]) -> Vec<Vec<usize>> {
    grid.iter().map(|row| row.iter().rev().copied().collect()).collect()
}

fn orientations(grid: Vec<Vec<usize>>) -> Vec<Vec<Vec<usize>>> {
    let mut out = Vec::with_capacity(8);
    let mut g = grid;
    for _ in 0..4 {
        out.push(flip(&g));
        let next = rotate(&g);
        out.push(g);
        g = next;
    }
    out
}

fn find_pos(g: &[Vec<usize>], id: usize) -> (isize, isize) {
    for (r, row) in g.iter().enumerate() {
        if let Some(c) = row.iter().position(|&v| v == id) {
            return (r as isize, c as isize);
        }
    }
    panic!("id {id} not in grid");
}

fn part2(input: &str) -> String {
    let (x, y) = locate(input, &[(47, 30), (29, 59), (56, 35)], 2026);
    format!("{x},{y}")
}

fn locate(input: &str, id_pos: &[(isize, isize)], target: usize) -> (isize, isize) {
    let grid = orientations(build_grid(input))
        .into_iter()
        .find(|g| {
            let base = find_pos(g, 1);
            id_pos.iter().enumerate().all(|(i, &(tx, ty))| {
                let (r, c) = find_pos(g, i + 1);
                // same offset from ID 1 as in the target coordinates
                (r - base.0, c - base.1) == (tx - id_pos[0].0, ty - id_pos[0].1)
            })
        })
        .expect("no orientation matches the given coordinates");

    // Puzzle coordinates = grid index + offset
    let (r1, c1) = find_pos(&grid, 1);
    let offset = (id_pos[0].0 - r1, id_pos[0].1 - c1);
    let (r, c) = find_pos(&grid, target);
    (r + offset.0, c + offset.1)
}