mod input;
use std::io;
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
    let args = std::env::args_os()
        .skip(1)
        .map(|arg| arg.into_string().map_err(|_| "arguments must be UTF-8"))
        .collect::<Result<Vec<_>, _>>();
    let args = match args {
        Ok(args) => args,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    if !args.is_empty() {
        eprintln!("unexpected arguments");
        return ExitCode::from(2);
    }
    let result = input::text(io::stdin().lock(), 1024 * 1024)
        .map_err(|error| format!("stdin: {error}"))
        .and_then(|input| run(&input, &args));
    match result {
        Ok(output) => {
            use std::io::Write;
            match std::io::stdout().lock().write_all(output.as_bytes()) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) if error.kind() == std::io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("stdout: {error}");
                    ExitCode::from(2)
                }
            }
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
        assert_eq!(run(include_str!("../../examples/input.txt"), &[]).unwrap(), "can_enter 16 false\ncan_enter 17 false\ncan_enter 18 true\ncan_enter 19 true\ncan_enter 20 true\n");
    }
    #[test]
    fn rejects_bad_input() {
        assert!(run("x ne 0 1 2", &[]).is_err());
    }
}
