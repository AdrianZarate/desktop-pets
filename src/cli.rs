pub const DEFAULT_COUNT: usize = 1;
pub const MIN_COUNT: usize = 1;
pub const MAX_COUNT: usize = 32;

pub const USAGE: &str = "Usage: mascota-virtual [--count N]
Show N pixel-art pets on top of all monitors (default: 1).

Options:
  --count N    Number of pets to show (1-32, default 1)
  --help       Print this help and exit
";

#[derive(Debug, PartialEq, Eq)]
pub enum CliAction {
    Run { count: usize },
    Help,
}

pub fn parse_args<I, S>(args: I) -> Result<CliAction, String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut iter = args.into_iter().map(|s| s.as_ref().to_string());
    let mut count = DEFAULT_COUNT;

    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--help" => return Ok(CliAction::Help),
            "--count" => {
                let Some(raw) = iter.next() else {
                    return Err("error: --count requires a value".to_string());
                };
                count = parse_count(&raw)?;
            }
            other => return Err(format!("error: unknown argument '{other}'")),
        }
    }

    Ok(CliAction::Run { count })
}

fn parse_count(raw: &str) -> Result<usize, String> {
    let invalid = || {
        format!(
            "error: invalid --count value '{raw}': expected an integer between {MIN_COUNT} and {MAX_COUNT}"
        )
    };
    let value: usize = raw.parse().map_err(|_| invalid())?;
    if !(MIN_COUNT..=MAX_COUNT).contains(&value) {
        return Err(invalid());
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<CliAction, String> {
        parse_args(args.iter().copied())
    }

    #[test]
    fn default_is_one_pet() {
        assert_eq!(parse(&[]), Ok(CliAction::Run { count: 1 }));
    }

    #[test]
    fn parses_valid_count() {
        assert_eq!(parse(&["--count", "3"]), Ok(CliAction::Run { count: 3 }));
        assert_eq!(parse(&["--count", "32"]), Ok(CliAction::Run { count: 32 }));
    }

    #[test]
    fn help_flag_prints_usage() {
        assert_eq!(parse(&["--help"]), Ok(CliAction::Help));
        assert!(USAGE.contains("--count"));
    }

    #[test]
    fn rejects_invalid_count_with_exact_message() {
        assert_eq!(
            parse(&["--count", "abc"]),
            Err(
                "error: invalid --count value 'abc': expected an integer between 1 and 32"
                    .to_string()
            )
        );
        assert_eq!(
            parse(&["--count", "0"]),
            Err(
                "error: invalid --count value '0': expected an integer between 1 and 32"
                    .to_string()
            )
        );
        assert_eq!(
            parse(&["--count", "33"]),
            Err(
                "error: invalid --count value '33': expected an integer between 1 and 32"
                    .to_string()
            )
        );
    }

    #[test]
    fn rejects_missing_count_value() {
        assert_eq!(
            parse(&["--count"]),
            Err("error: --count requires a value".to_string())
        );
    }

    #[test]
    fn rejects_unknown_argument() {
        assert_eq!(
            parse(&["--bogus"]),
            Err("error: unknown argument '--bogus'".to_string())
        );
    }
}
