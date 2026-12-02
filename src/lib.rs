use std::io::ErrorKind;

/// Loads both parts of a day's input.
///
/// `part 1` is required; `part 2` is `None` when its file does not exist.
pub fn get_day_content(day: u32) -> (String, Option<String>) {
    let mode = std::env::args().nth(1).unwrap_or_else(|| "test".to_string());

    let kind = match mode.as_str() {
        "test" => "test",
        "input" => "input",
        other => panic!("unknown input mode {other:?}: expected \"test\" or \"input\""),
    };

    let part1 = read_required(&format!("inputs/{day}/{kind}1.txt"));
    let part2 = read_optional(&format!("inputs/{day}/{kind}2.txt"));

    (part1, part2)
}

fn read_required(path: &str) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|err| panic!("failed to read {path}: {err}"))
}

fn read_optional(path: &str) -> Option<String> {
    match std::fs::read_to_string(path) {
        Ok(content) => Some(content),
        Err(err) if err.kind() == ErrorKind::NotFound => None,
        Err(err) => panic!("failed to read {path}: {err}"),
    }
}
