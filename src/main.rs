//! fmode: report and normalize file permission bits.

mod mode;
mod report;

use mode::Mode;

const USAGE: &str = "usage: fmode <octal> [--check <octal>] [--umask <octal>] [--symbolic]";

#[derive(Debug)]
struct Config {
    spec: Mode,
    check: Option<Mode>,
    umask: Option<Mode>,
    symbolic: bool,
}

fn parse_args(argv: &[String]) -> Result<Config, String> {
    let mut spec: Option<Mode> = None;
    let mut check: Option<Mode> = None;
    let mut umask: Option<Mode> = None;
    let mut symbolic = false;
    let mut index = 0;

    while index < argv.len() {
        let arg = argv[index].as_str();
        match arg {
            "--check" => {
                index += 1;
                let value = argv.get(index).ok_or("--check requires a mode")?;
                check = Some(Mode::from_octal(value).map_err(|err| err.to_string())?);
            }
            "--umask" => {
                index += 1;
                let value = argv.get(index).ok_or("--umask requires a mode")?;
                umask = Some(Mode::from_octal(value).map_err(|err| err.to_string())?);
            }
            "--symbolic" => symbolic = true,
            "-h" | "--help" => return Err(USAGE.to_string()),
            other if other.starts_with('-') => return Err(format!("unknown flag: {other}")),
            other => {
                if spec.is_some() {
                    return Err("only one mode spec is accepted".to_string());
                }
                spec = Some(Mode::from_octal(other).map_err(|err| err.to_string())?);
            }
        }
        index += 1;
    }

    let spec = spec.ok_or_else(|| USAGE.to_string())?;
    Ok(Config { spec, check, umask, symbolic })
}

fn run(config: &Config) -> i32 {
    let mut effective = config.spec.normalized();
    if let Some(mask) = config.umask {
        effective = effective.apply_umask(mask.permissions());
    }

    if config.symbolic {
        println!("{}", effective.symbolic());
    } else {
        println!("mode   {}  {}", effective.octal(), effective.symbolic());
    }

    match config.check {
        Some(expected) => {
            let diffs = report::diff(expected.normalized(), effective);
            if diffs.is_empty() {
                println!("check  ok");
                0
            } else {
                for line in report::describe(&diffs) {
                    println!("diff   {line}");
                }
                report::exit_code(&diffs)
            }
        }
        None => 0,
    }
}

fn main() {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    match parse_args(&argv) {
        Ok(config) => std::process::exit(run(&config)),
        Err(message) => {
            eprintln!("{message}");
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn argv(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| item.to_string()).collect()
    }

    #[test]
    fn parses_plain_spec() {
        let config = parse_args(&argv(&["0755"])).unwrap();
        assert_eq!(config.spec.octal(), "0755");
        assert!(config.check.is_none());
    }

    #[test]
    fn parses_check_pair() {
        let config = parse_args(&argv(&["0755", "--check", "644"])).unwrap();
        assert_eq!(config.check.unwrap().octal(), "0644");
    }

    #[test]
    fn rejects_duplicate_spec() {
        assert!(parse_args(&argv(&["755", "644"])).is_err());
    }

    #[test]
    fn rejects_unknown_flag() {
        assert!(parse_args(&argv(&["755", "--loud"])).is_err());
    }

    #[test]
    fn check_mismatch_exits_one() {
        let config = parse_args(&argv(&["0755", "--check", "0644"])).unwrap();
        assert_eq!(run(&config), 1);
    }

    #[test]
    fn check_match_exits_zero() {
        let config = parse_args(&argv(&["0755", "--check", "755"])).unwrap();
        assert_eq!(run(&config), 0);
    }
}
