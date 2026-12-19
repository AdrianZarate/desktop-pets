pub const MIN_COUNT: usize = 1;
pub const MAX_COUNT: usize = 32;

pub const USAGE: &str = "Usage: mascota-virtual [--count N | --selector]
Show pixel-art pets on top of all monitors.

Options:
  --count N    Number of pets to show (1-32). Without --count, restores the
               saved selection and opens the pet selector.
  --selector   Open the pet selector window directly
  --help       Print this help and exit
";

#[derive(Debug, PartialEq, Eq)]
pub enum CliAction {
    Run { count: Option<usize> },
    Selector,
    Help,
}

pub fn parse_args<I, S>(args: I) -> Result<CliAction, String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut iter = args.into_iter().map(|s| s.as_ref().to_string());
    let mut count = None;
    let mut selector = false;

    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--help" => return Ok(CliAction::Help),
            "--selector" => selector = true,
            "--count" => {
                let Some(raw) = iter.next() else {
                    return Err("error: --count requires a value".to_string());
                };
                count = Some(parse_count(&raw)?);
            }
            other => return Err(format!("error: unknown argument '{other}'")),
        }
    }

    if selector {
        if count.is_some() {
            return Err("error: --selector cannot be combined with --count".to_string());
        }
        Ok(CliAction::Selector)
    } else {
        Ok(CliAction::Run { count })
    }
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
    fn no_args_restores_saved_selection_and_opens_selector() {
        assert_eq!(parse(&[]), Ok(CliAction::Run { count: None }));
    }

    #[test]
    fn parses_valid_count() {
        assert_eq!(
            parse(&["--count", "3"]),
            Ok(CliAction::Run { count: Some(3) })
        );
        assert_eq!(
            parse(&["--count", "32"]),
            Ok(CliAction::Run { count: Some(32) })
        );
    }

    #[test]
    fn parses_selector_flag() {
        assert_eq!(parse(&["--selector"]), Ok(CliAction::Selector));
    }

    #[test]
    fn rejects_selector_combined_with_count() {
        assert_eq!(
            parse(&["--selector", "--count", "2"]),
            Err("error: --selector cannot be combined with --count".to_string())
        );
    }

    #[test]
    fn help_flag_prints_usage() {
        assert_eq!(parse(&["--help"]), Ok(CliAction::Help));
        assert!(USAGE.contains("--count"));
        assert!(USAGE.contains("--selector"));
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
