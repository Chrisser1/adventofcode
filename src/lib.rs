/// Reads the puzzle input for `day` from `inputs/dayN/`.
///
/// - no flag:        `input`
/// - `--test`:       `test`
/// - `--test N`:     `testN` (also accepts `--test=N`)
///
/// Each name is tried with a `.txt` extension first, then without.
pub fn input(day: u8) -> String {
    let name = file_name(&std::env::args().skip(1).collect::<Vec<_>>());
    let dir = format!("inputs/day{day}");
    for path in [format!("{dir}/{name}.txt"), format!("{dir}/{name}")] {
        if let Ok(s) = std::fs::read_to_string(&path) {
            return s;
        }
    }
    panic!("could not read {dir}/{name}[.txt]")
}

fn file_name(args: &[String]) -> String {
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if let Some(n) = arg.strip_prefix("--test=") {
            return format!("test{n}");
        }
        if arg == "--test" {
            let n = iter.next().filter(|n| n.chars().all(|c| c.is_ascii_digit()));
            return format!("test{}", n.map_or("", |n| n));
        }
    }
    "input".to_string()
}
