use std::collections::HashMap;

#[derive(Debug)]
enum Instruction<'a> {
    At((isize, isize)),
    From((isize, isize), &'a str),
    Between(&'a str, &'a str)
}

fn parse_pairs(s: &str) -> (isize, isize) {
    let (a, b) = s.split_once(',').unwrap();
    (a.parse().unwrap(), b.parse().unwrap())
}

impl<'a> Instruction<'a> {
    fn parse(line: &'a str) -> (&'a str, Instruction<'a>) {
        let words: Vec<&str> = line.split_whitespace().collect();
        let instr = match words.as_slice() {
            [_, "is", "at", pos] => Instruction::At(parse_pairs(pos)),
            [_, "is", off, "from", other] => Instruction::From(parse_pairs(off), other),
            [_, "is", "between", from, "and", to] => Instruction::Between(from, to),
            _ => panic!("Bad line: {line}"),
        };
        (words[0], instr)
    }

    /// The instruction for `name` as a linear equation: sum(coef * name) = rhs
    ///   At(p)         ->  name          = p
    ///   From(o, b)    ->  name - b      = o
    ///   Between(a, b) ->  2*name - a - b = 0
    fn equation(&self, name: &'a str) -> (Vec<(&'a str, f64)>, (f64, f64)) {
        let (terms, (x, y)) = match *self {
            Instruction::At(p) => (vec![(name, 1.0)], p),
            Instruction::From(o, b) => (vec![(name, 1.0), (b, -1.0)], o),
            Instruction::Between(a, b) => (vec![(name, 2.0), (a, -1.0), (b, -1.0)], (0, 0)),
        };
        (terms, (x as f64, y as f64))
    }
}

fn main() {
    let input = adventofcode::input(7);
    println!("Part 1: {:?}", part1(&input));
    println!("Part 2: {:?}", part2(&input));
}

fn part1(input: &str) -> (isize, isize) {
    let equations: Vec<_> = input.lines()
        .map(|line| {
            let (n, instr) = Instruction::parse(line);
            instr.equation(n)
        })
        .collect();
    solve(equations, "SHOVEL")
}

fn part2(input: &str) -> (isize, isize) {
    let equations: Vec<_> = input.lines()
        .map(|line| {
            let (n, instr) = Instruction::parse(line);
            instr.equation(n)
        })
        .collect();
    solve(equations, "X")
}

/// Solves the equations one at a time. `solved[v] = (terms, rhs)` means
/// v + sum(terms) = rhs, where terms only contain names not yet solved.
fn solve<'a>(equations: Vec<(Vec<(&'a str, f64)>, (f64, f64))>, target: &str) -> (isize, isize) {
    let mut solved: HashMap<&str, (HashMap<&str, f64>, (f64, f64))> = HashMap::new();
    for (terms, mut rhs) in equations {
        let mut eq: HashMap<&str, f64> = HashMap::new();

        // Substitute names we already have an expression for
        for (v, c) in terms {
            match solved.get(v) {
                Some((row, r)) => {
                    row.iter().for_each(|(w, k)| *eq.entry(w).or_default() -= c * k);
                    rhs = (rhs.0 - c * r.0, rhs.1 - c * r.1);
                }
                None => *eq.entry(v).or_default() += c,
            }
        }
        eq.retain(|_, c| c.abs() > 1e-9);

        // Solve for one remaining name and substitute it into all earlier ones
        let Some((&p, &cp)) = eq.iter().max_by(|a, b| a.1.abs().total_cmp(&b.1.abs())) else { continue };
        eq.remove(p);
        eq.values_mut().for_each(|c| *c /= cp);
        rhs = (rhs.0 / cp, rhs.1 / cp);
        for (row, r) in solved.values_mut() {
            if let Some(c) = row.remove(p) {
                eq.iter().for_each(|(w, k)| *row.entry(w).or_default() -= c * k);
                row.retain(|_, k| k.abs() > 1e-9);
                *r = (r.0 - c * rhs.0, r.1 - c * rhs.1);
            }
        }
        solved.insert(p, (eq, rhs));
    }
    match solved.get(target) {
        Some((row, (x, y))) if row.is_empty() => (x.round() as isize, y.round() as isize),
        _ => panic!("{target} is not determined"),
    }
}