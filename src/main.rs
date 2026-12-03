use std::env;
use std::process::ExitCode;

use durparse::{format_total, parse_duration};

const USAGE: &str = "usage: <duration> [--to sec|min|hour|day]";

fn main() -> ExitCode {
    match run(env::args().skip(1).collect()) {
        Ok(line) => {
            println!("{line}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
    }
}

fn run(args: Vec<String>) -> Result<String, String> {
    let mut duration: Option<String> = None;
    let mut target = String::from("sec");
    let mut iter = args.into_iter();

    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "-h" | "--help" => return Err(USAGE.to_string()),
            "--to" => {
                target = iter
                    .next()
                    .ok_or_else(|| format!("--to needs a value\n{USAGE}"))?;
            }
            other if other.starts_with("--to=") => {
                target = other["--to=".len()..].to_string();
            }
            other if other.starts_with('-') => {
                return Err(format!("unknown flag `{other}`\n{USAGE}"));
            }
            other => {
                if duration.is_some() {
                    return Err(format!("only one duration is accepted\n{USAGE}"));
                }
                duration = Some(other.to_string());
            }
        }
    }

    let raw = duration.ok_or_else(|| format!("no duration given\n{USAGE}"))?;
    let seconds = parse_duration(&raw).map_err(|err| format!("{raw}: {err}"))?;
    format_total(seconds, &target).map_err(|err| format!("--to {target}: {err}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_hours_and_minutes() {
        let args = vec!["1h30m".to_string(), "--to".to_string(), "sec".to_string()];
        assert_eq!(run(args).unwrap(), "5400");
    }

    #[test]
    fn converts_to_hours() {
        let args = vec!["2d4h".to_string(), "--to=hour".to_string()];
        assert_eq!(run(args).unwrap(), "52");
    }

    #[test]
    fn missing_duration_is_an_error() {
        let args = vec!["--to".to_string(), "min".to_string()];
        assert!(run(args).is_err());
    }

    #[test]
    fn unknown_unit_is_reported() {
        let err = run(vec!["5q".to_string()]).unwrap_err();
        assert!(err.contains("unknown unit"));
    }
}
