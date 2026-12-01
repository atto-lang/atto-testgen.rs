use std::io::{self, Read};
use std::process::ExitCode;

fn rows(input: &str) -> impl Iterator<Item = (usize, Vec<&str>)> {
    input.lines().enumerate().filter_map(|(i, line)| {
        let line = line.trim();
        (!line.is_empty() && !line.starts_with('#'))
            .then(|| (i + 1, line.split_ascii_whitespace().collect()))
    })
}
fn number<T: std::str::FromStr>(value: &str, line: usize) -> Result<T, String> {
    value
        .parse()
        .map_err(|_| format!("line {line}: invalid number {value}"))
}

use std::collections::BTreeSet;
fn run(input: &str, _args: &[String]) -> Result<String, String> {
    let mut out = String::new();
    for (line, f) in rows(input) {
        let [name, op, t, min, max] = f.as_slice() else {
            return Err(format!("line {line}: invalid predicate"));
        };
        let (t, min, max): (i64, i64, i64) =
            (number(t, line)?, number(min, line)?, number(max, line)?);
        if min > max || !matches!(*op, "lt" | "le" | "eq" | "ge" | "gt") {
            return Err(format!("line {line}: invalid comparison or range"));
        }
        let candidates = BTreeSet::from([
            Some(min),
            Some(max),
            t.checked_sub(1),
            Some(t),
            t.checked_add(1),
        ]);
        for x in candidates
            .into_iter()
            .flatten()
            .filter(|x| (min..=max).contains(x))
        {
            let pass = match *op {
                "lt" => x < t,
                "le" => x <= t,
                "eq" => x == t,
                "ge" => x >= t,
                _ => x > t,
            };
            out.push_str(&format!("{name} {x} {pass}\n"));
        }
    }
    Ok(out)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut input = String::new();
    let result = io::stdin()
        .read_to_string(&mut input)
        .map_err(|error| format!("stdin: {error}"))
        .and_then(|_| run(&input, &args));
    match result {
        Ok(output) => {
            print!("{output}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example() {
        assert_eq!(run(include_str!("../examples/input.txt"), &[]).unwrap(), "can_enter 16 false\ncan_enter 17 false\ncan_enter 18 true\ncan_enter 19 true\ncan_enter 20 true\n");
    }
    #[test]
    fn rejects_bad_input() {
        assert!(run("x ne 0 1 2", &[]).is_err());
    }
}
