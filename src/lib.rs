/// Reads `inputs/dayN/final.txt`, or `test.txt` when run with `--test`.
pub fn input(day: u8) -> String {
    let file = if std::env::args().any(|a| a == "--test") { "test" } else { "final" };
    let path = format!("inputs/day{day}/{file}.txt");
    std::fs::read_to_string(&path).unwrap_or_else(|_| panic!("could not read {path}"))
}
