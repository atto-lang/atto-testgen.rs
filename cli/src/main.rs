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

const MAX_RANDOM_CASES: usize = 4096;
const MAX_OUTPUT: usize = 4 * 1024 * 1024;

// SplitMix64, pinned algorithm for portable corpus reproduction.
// Not cryptographic; intended only for deterministic test data.
fn next_word(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9e3779b97f4a7c15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}

// Map the full u64 domain to a signed inclusive range. Multiply-high
// bounds the work to a single draw (tiny bias for non-power-of-two ranges).
fn sample(state: &mut u64, min: i64, max: i64) -> i64 {
    let width = (i128::from(max) - i128::from(min) + 1) as u128;
    let offset = (u128::from(next_word(state)) * width) >> 64;
    (i128::from(min) + offset as i128) as i64
}

fn options(args: &[String]) -> Result<(u64, usize), String> {
    match args {
        [] => Ok((0, 0)),
        [mode, seed, count] if mode == "--fuzz" => {
            let seed = seed.parse::<u64>().map_err(|_| "invalid seed")?;
            let count = count.parse::<usize>().map_err(|_| "invalid count")?;
            if !(1..=MAX_RANDOM_CASES).contains(&count) {
                return Err("count must be between 1 and 4096".into());
            }
            Ok((seed, count))
        }
        _ => Err("usage: atto-testgen [--fuzz SEED COUNT]".into()),
    }
}

fn run(input: &str, args: &[String]) -> Result<String, String> {
    let (mut seed, count) = options(args)?;
    let mut draws_left = 65_536usize;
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
        let mut candidates = BTreeSet::from([
            Some(min),
            Some(max),
            t.checked_sub(1),
            Some(t),
            t.checked_add(1),
        ]);
        if count > draws_left {
            return Err("total random draw budget exceeded".into());
        }
        draws_left -= count;
        for _ in 0..count {
            candidates.insert(Some(sample(&mut seed, min, max)));
        }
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
            let row = format!("{name} {x} {pass}\n");
            if row.len() > MAX_OUTPUT - out.len() {
                return Err("output budget exceeded".into());
            }
            out.push_str(&row);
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
    fn seeded_corpus_is_reproducible_and_bounded() {
        let args = ["--fuzz", "42", "64"].map(str::to_owned);
        let input = "x lt 0 -9223372036854775808 9223372036854775807";
        let a = run(input, &args).unwrap();
        assert_eq!(a, run(input, &args).unwrap());
        assert_ne!(a, run(input, &["--fuzz", "43", "64"].map(str::to_owned)).unwrap());
        assert!(a.lines().count() > 5 && a.lines().count() <= 69);
        for row in a.lines() {
            let f: Vec<_> = row.split_ascii_whitespace().collect();
            let x: i64 = f[1].parse().unwrap();
            assert_eq!(f[2], if x < 0 { "true" } else { "false" });
        }
        assert_eq!(run("x eq 7 7 7", &args).unwrap(), "x 7 true\n");
        assert!(run("x eq 0 0 1", &["--fuzz", "1", "4097"].map(str::to_owned)).is_err());
        let many = "x eq 0 0 1\n".repeat(17);
        assert!(run(&many, &["--fuzz", "1", "4096"].map(str::to_owned)).is_err());
    }
    #[test]
    fn rng_version_is_pinned() {
        assert_eq!(next_word(&mut 0), 0xe220a8397b1dcdaf);
    }

    #[test]
    fn sampled_range_and_order_properties() {
        let endpoints = [i64::MIN, i64::MIN + 1, -1, 0, 1, i64::MAX - 1, i64::MAX];
        for &min in &endpoints {
            for &max in &endpoints {
                if min > max { continue; }
                for seed in 0..64 {
                    let mut state = seed;
                    for _ in 0..32 {
                        let x = sample(&mut state, min, max);
                        assert!((min..=max).contains(&x));
                    }
                }
            }
        }
        for min in -4..=4 {
            for max in min..=4 {
                for cutoff in -5..=5 {
                    let input = format!("x eq {cutoff} {min} {max}");
                    let result = run(&input, &["--fuzz", "42", "16"].map(str::to_owned)).unwrap();
                    let cases: Vec<i64> = result.lines().map(|row| {
                        let parts: Vec<_> = row.split_ascii_whitespace().collect();
                        let x = parts[1].parse::<i64>().unwrap();
                        assert_eq!(parts[2], if x == cutoff { "true" } else { "false" });
                        x
                    }).collect();
                    assert_eq!(cases.first(), Some(&min));
                    assert_eq!(cases.last(), Some(&max));
                    assert!(cases.windows(2).all(|w| w[0] < w[1]));
                }
            }
        }
    }
    #[test]
    fn rejects_bad_input() {
        assert!(run("x ne 0 1 2", &[]).is_err());
    }
}

#[cfg(test)]
mod portable_sampler_regressions {
    use super::*;

    #[test]
    fn splitmix64_sequence_is_pinned_across_targets() {
        let expected = [0xe220a8397b1dcdaf, 0x6e789e6aa1b965f4, 0x06c45d188009454f, 0xf88bb8a8724c81ec, 0x1b39896a51a8749b, 0x53cb9f0c747ea2ea, 0x2c829abe1f4532e1, 0xc584133ac916ab3c];
        let mut state = 0;
        for word in expected {
            assert_eq!(next_word(&mut state), word);
        }
    }

    #[test]
    fn full_width_and_boundary_sampling_match_exact_quotient() {
        let bounds = [i64::MIN, i64::MIN + 1, -1, 0, 1, i64::MAX - 1, i64::MAX];
        for lo in bounds {
            for hi in bounds {
                if lo > hi {
                    continue;
                }
                for seed in [0, 1, 42, u64::MAX - 1, u64::MAX] {
                    let mut state = seed;
                    let mut oracle_state = seed;
                    for _ in 0..64 {
                        let word = u128::from(next_word(&mut oracle_state));
                        let width = (i128::from(hi) - i128::from(lo) + 1) as u128;
                        let expected = i128::from(lo) + (word * width / (1_u128 << 64)) as i128;
                        assert_eq!(i128::from(sample(&mut state, lo, hi)), expected);
                        assert_eq!(state, oracle_state);
                    }
                }
            }
        }
    }
}
