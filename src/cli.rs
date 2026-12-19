use crate::sprite::Species;

pub const MIN_COUNT: usize = 1;
pub const MAX_COUNT: usize = 32;

pub const USAGE: &str =
    "Uso: mascota-virtual [--count N | --pet <especie>[,<especie>...] | --selector]
Mostrá mascotas virtuales de pixel art sobre todas tus pantallas.

Opciones:
  --count N    Cantidad de mascotas (1-32); las especies se eligen al azar.
               Sin --count ni --pet, restaura tu selección guardada y abre el
               selector de mascotas.
  --pet LISTA  Especies a mostrar separadas por coma: gato, perro, vaca,
               caballo, pollo, luffy, zoro, sanji, tomoe, law, messi,
               cristiano (alias ronaldo), leclerc (también se aceptan cat,
               dog, cow, horse, chicken; sin distinguir mayúsculas; se
               permiten repetidas). No abre el selector ni modifica la
               selección guardada.
  --selector   Abre directamente la ventana para elegir mascotas
  --autostart  (interno) Inicia con Windows: restaura tu selección guardada
               sin abrir el selector
  --help       Muestra esta ayuda y sale
";

const SPECIES_HELP: &str =
    "gato, perro, vaca, caballo, pollo, luffy, zoro, sanji, tomoe, law, messi, cristiano, leclerc";

#[derive(Debug, PartialEq, Eq)]
pub enum CliAction {
    Run {
        count: Option<usize>,
        pets: Option<Vec<Species>>,
    },
    Selector,
    Autostart,
    Help,
}

pub fn parse_args<I, S>(args: I) -> Result<CliAction, String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut iter = args.into_iter().map(|s| s.as_ref().to_string());
    let mut count = None;
    let mut pets: Option<Vec<Species>> = None;
    let mut selector = false;
    let mut autostart = false;

    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--help" => return Ok(CliAction::Help),
            "--selector" => selector = true,
            "--autostart" => autostart = true,
            "--count" => {
                let Some(raw) = iter.next() else {
                    return Err("error: --count necesita un valor".to_string());
                };
                count = Some(parse_count(&raw)?);
            }
            "--pet" => {
                let Some(raw) = iter.next() else {
                    return Err("error: --pet necesita un valor".to_string());
                };
                let parsed = parse_pet_list(&raw)?;
                match &mut pets {
                    Some(list) => list.extend(parsed),
                    None => pets = Some(parsed),
                }
            }
            other => return Err(format!("error: argumento desconocido '{other}'")),
        }
    }

    if pets.as_ref().is_some_and(|list| list.len() > MAX_COUNT) {
        return Err(format!(
            "error: --pet admite como máximo {MAX_COUNT} mascotas"
        ));
    }

    if autostart {
        if selector {
            return Err("error: --autostart no se puede combinar con --selector".to_string());
        }
        if count.is_some() {
            return Err("error: --autostart no se puede combinar con --count".to_string());
        }
        if pets.is_some() {
            return Err("error: --autostart no se puede combinar con --pet".to_string());
        }
        Ok(CliAction::Autostart)
    } else if selector {
        if count.is_some() {
            return Err("error: --selector no se puede combinar con --count".to_string());
        }
        if pets.is_some() {
            return Err("error: --selector no se puede combinar con --pet".to_string());
        }
        Ok(CliAction::Selector)
    } else if count.is_some() && pets.is_some() {
        Err("error: --pet no se puede combinar con --count".to_string())
    } else {
        Ok(CliAction::Run { count, pets })
    }
}

fn parse_pet_list(raw: &str) -> Result<Vec<Species>, String> {
    let invalid = || {
        format!(
            "error: valor inválido para --pet '{raw}': se esperaba una lista de especies separadas por coma ({SPECIES_HELP})"
        )
    };
    if raw.trim().is_empty() {
        return Err(invalid());
    }
    let mut pets = Vec::new();
    for token in raw.split(',') {
        let token = token.trim();
        if token.is_empty() {
            return Err(invalid());
        }
        let species = Species::from_keyword(token).ok_or_else(|| {
            format!("error: especie desconocida '{token}': las especies válidas son {SPECIES_HELP}")
        })?;
        pets.push(species);
    }
    Ok(pets)
}

fn parse_count(raw: &str) -> Result<usize, String> {
    let invalid = || {
        format!(
            "error: valor inválido para --count '{raw}': se esperaba un entero entre {MIN_COUNT} y {MAX_COUNT}"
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
        assert_eq!(
            parse(&[]),
            Ok(CliAction::Run {
                count: None,
                pets: None,
            })
        );
    }

    #[test]
    fn parses_valid_count() {
        assert_eq!(
            parse(&["--count", "3"]),
            Ok(CliAction::Run {
                count: Some(3),
                pets: None,
            })
        );
        assert_eq!(
            parse(&["--count", "32"]),
            Ok(CliAction::Run {
                count: Some(32),
                pets: None,
            })
        );
    }

    #[test]
    fn parses_pet_list_with_spanish_and_english_names() {
        assert_eq!(
            parse(&["--pet", "gato,Perro,VACA,pollo,cat,DOG"]),
            Ok(CliAction::Run {
                count: None,
                pets: Some(vec![
                    Species::Cat,
                    Species::Dog,
                    Species::Cow,
                    Species::Chicken,
                    Species::Cat,
                    Species::Dog,
                ]),
            })
        );
        assert_eq!(
            parse(&["--pet", "caballo,horse,CHICKEN"]),
            Ok(CliAction::Run {
                count: None,
                pets: Some(vec![Species::Horse, Species::Horse, Species::Chicken,]),
            })
        );
    }

    #[test]
    fn pet_list_allows_repeats() {
        assert_eq!(
            parse(&["--pet", "gato,gato,perro"]),
            Ok(CliAction::Run {
                count: None,
                pets: Some(vec![Species::Cat, Species::Cat, Species::Dog]),
            })
        );
    }

    #[test]
    fn parses_new_characters_case_insensitively() {
        let action = parse(&["--pet", "luffy,ZORO"]).expect("luffy and zoro must parse");
        let CliAction::Run {
            pets: Some(pets), ..
        } = action
        else {
            panic!("expected --pet run action");
        };
        let keywords: Vec<&str> = pets.iter().map(|species| species.keyword()).collect();
        assert_eq!(keywords, vec!["luffy", "zoro"]);
    }

    #[test]
    fn parses_six_new_characters_and_the_ronaldo_alias() {
        let action = parse(&[
            "--pet",
            "Sanji,TOMOE,law,Messi,CRISTIANO,ronaldo,Leclerc,Ronaldo",
        ])
        .expect("new characters must parse");
        let CliAction::Run {
            pets: Some(pets), ..
        } = action
        else {
            panic!("expected --pet run action");
        };
        let keywords: Vec<&str> = pets.iter().map(|species| species.keyword()).collect();
        assert_eq!(
            keywords,
            vec![
                "sanji",
                "tomoe",
                "law",
                "messi",
                "cristiano",
                "cristiano",
                "leclerc",
                "cristiano"
            ]
        );
        assert_eq!(pets[4], Species::Cristiano);
    }

    #[test]
    fn rejects_unknown_species_with_exact_message() {
        let valid = "gato, perro, vaca, caballo, pollo, luffy, zoro, sanji, tomoe, law, messi, cristiano, leclerc";
        assert_eq!(
            parse(&["--pet", "unicorn"]),
            Err(format!(
                "error: especie desconocida 'unicorn': las especies válidas son {valid}"
            ))
        );
        assert_eq!(
            parse(&["--pet", "gato,dragon"]),
            Err(format!(
                "error: especie desconocida 'dragon': las especies válidas son {valid}"
            ))
        );
    }

    #[test]
    fn rejects_empty_or_malformed_pet_list() {
        let valid = "gato, perro, vaca, caballo, pollo, luffy, zoro, sanji, tomoe, law, messi, cristiano, leclerc";
        assert_eq!(
            parse(&["--pet", ""]),
            Err(format!(
                "error: valor inválido para --pet '': se esperaba una lista de especies separadas por coma ({valid})"
            ))
        );
        assert_eq!(
            parse(&["--pet", "gato,"]),
            Err(format!(
                "error: valor inválido para --pet 'gato,': se esperaba una lista de especies separadas por coma ({valid})"
            ))
        );
    }

    #[test]
    fn rejects_missing_pet_value() {
        assert_eq!(
            parse(&["--pet"]),
            Err("error: --pet necesita un valor".to_string())
        );
    }

    #[test]
    fn rejects_pet_combined_with_count_or_selector() {
        assert_eq!(
            parse(&["--pet", "gato", "--count", "2"]),
            Err("error: --pet no se puede combinar con --count".to_string())
        );
        assert_eq!(
            parse(&["--count", "2", "--pet", "gato"]),
            Err("error: --pet no se puede combinar con --count".to_string())
        );
        assert_eq!(
            parse(&["--pet", "gato", "--selector"]),
            Err("error: --selector no se puede combinar con --pet".to_string())
        );
    }

    #[test]
    fn parses_selector_flag() {
        assert_eq!(parse(&["--selector"]), Ok(CliAction::Selector));
    }

    #[test]
    fn parses_autostart_flag() {
        assert_eq!(parse(&["--autostart"]), Ok(CliAction::Autostart));
    }

    #[test]
    fn rejects_autostart_combined_with_selector_count_or_pet() {
        assert_eq!(
            parse(&["--autostart", "--selector"]),
            Err("error: --autostart no se puede combinar con --selector".to_string())
        );
        assert_eq!(
            parse(&["--selector", "--autostart"]),
            Err("error: --autostart no se puede combinar con --selector".to_string())
        );
        assert_eq!(
            parse(&["--autostart", "--count", "2"]),
            Err("error: --autostart no se puede combinar con --count".to_string())
        );
        assert_eq!(
            parse(&["--count", "2", "--autostart"]),
            Err("error: --autostart no se puede combinar con --count".to_string())
        );
        assert_eq!(
            parse(&["--autostart", "--pet", "gato"]),
            Err("error: --autostart no se puede combinar con --pet".to_string())
        );
        assert_eq!(
            parse(&["--pet", "gato", "--autostart"]),
            Err("error: --autostart no se puede combinar con --pet".to_string())
        );
    }

    #[test]
    fn rejects_selector_combined_with_count() {
        assert_eq!(
            parse(&["--selector", "--count", "2"]),
            Err("error: --selector no se puede combinar con --count".to_string())
        );
    }

    #[test]
    fn help_flag_prints_usage() {
        assert_eq!(parse(&["--help"]), Ok(CliAction::Help));
        assert!(USAGE.contains("--count"));
        assert!(USAGE.contains("--pet"));
        assert!(USAGE.contains("--selector"));
        assert!(USAGE.contains("--autostart"));
        assert!(USAGE.contains("interno"));
        for name in [
            "gato",
            "perro",
            "vaca",
            "caballo",
            "pollo",
            "luffy",
            "zoro",
            "sanji",
            "tomoe",
            "law",
            "messi",
            "cristiano",
            "leclerc",
        ] {
            assert!(USAGE.contains(name), "usage must list {name}");
        }
        assert!(
            USAGE.contains("ronaldo"),
            "usage must document the ronaldo alias"
        );
    }

    #[test]
    fn rejects_invalid_count_with_exact_message() {
        assert_eq!(
            parse(&["--count", "abc"]),
            Err(
                "error: valor inválido para --count 'abc': se esperaba un entero entre 1 y 32"
                    .to_string()
            )
        );
        assert_eq!(
            parse(&["--count", "0"]),
            Err(
                "error: valor inválido para --count '0': se esperaba un entero entre 1 y 32"
                    .to_string()
            )
        );
        assert_eq!(
            parse(&["--count", "33"]),
            Err(
                "error: valor inválido para --count '33': se esperaba un entero entre 1 y 32"
                    .to_string()
            )
        );
    }

    #[test]
    fn rejects_missing_count_value() {
        assert_eq!(
            parse(&["--count"]),
            Err("error: --count necesita un valor".to_string())
        );
    }

    #[test]
    fn rejects_unknown_argument() {
        assert_eq!(
            parse(&["--bogus"]),
            Err("error: argumento desconocido '--bogus'".to_string())
        );
    }
}
