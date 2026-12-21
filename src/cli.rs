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
               cristiano (alias ronaldo), leclerc, pato (alias duck), ace,
               spiderman (alias spidey), arbolito (alias arbol, tree) y asta
               (también se aceptan cat, dog, cow, horse, chicken; sin
               distinguir mayúsculas; se permiten repetidas). No abre el
               selector ni modifica la selección guardada.
  --selector   Abre directamente la ventana para elegir mascotas
  --autostart  (interno) Inicia con Windows: restaura tu selección guardada
               sin abrir el selector
  --updated-from PID
               (interno) Espera a que termine el proceso PID (lo usa la
               actualización automática) y restaura tus mascotas guardadas
  --open-selector
               (interno) Junto con --updated-from, vuelve a abrir el selector
               cuando la actualización se inició desde el selector
  --check-update
               Busca actualizaciones en GitHub (como «Buscar actualizaciones»
               de la bandeja), muestra la versión actual y la última y sale
  --version    Muestra la versión de la app (por ejemplo «mascota-virtual
               0.1.2») y sale
  --help       Muestra esta ayuda y sale
";

const SPECIES_HELP: &str =
    "gato, perro, vaca, caballo, pollo, luffy, zoro, sanji, tomoe, law, messi, cristiano, leclerc, pato, ace, spiderman, arbolito, asta";

#[derive(Debug, PartialEq, Eq)]
pub enum CliAction {
    Run {
        count: Option<usize>,
        pets: Option<Vec<Species>>,
    },
    Selector,
    Autostart,
    CheckUpdate,
    Updated {
        from_pid: u32,
        open_selector: bool,
    },
    Version,
    Help,
}

pub fn version_output() -> String {
    format!("mascota-virtual {}\n", env!("CARGO_PKG_VERSION"))
}

pub fn parse_args<I, S>(args: I) -> Result<CliAction, String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let args: Vec<String> = args.into_iter().map(|s| s.as_ref().to_string()).collect();
    if args.iter().any(|arg| arg == "--version") {
        if args.len() == 1 {
            return Ok(CliAction::Version);
        }
        return Err("error: --version no se puede combinar con otras opciones".to_string());
    }
    let mut iter = args.into_iter();
    let mut count = None;
    let mut pets: Option<Vec<Species>> = None;
    let mut selector = false;
    let mut autostart = false;
    let mut check_update = false;
    let mut updated_from: Option<u32> = None;
    let mut open_selector = false;

    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--help" => return Ok(CliAction::Help),
            "--selector" => selector = true,
            "--autostart" => autostart = true,
            "--check-update" => check_update = true,
            "--open-selector" => open_selector = true,
            "--updated-from" => {
                let Some(raw) = iter.next() else {
                    return Err("error: --updated-from necesita un valor".to_string());
                };
                updated_from = Some(parse_pid(&raw)?);
            }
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

    if check_update {
        if selector
            || autostart
            || count.is_some()
            || pets.is_some()
            || updated_from.is_some()
            || open_selector
        {
            return Err(
                "error: --check-update no se puede combinar con otras opciones".to_string(),
            );
        }
        return Ok(CliAction::CheckUpdate);
    }

    if let Some(from_pid) = updated_from {
        if selector {
            return Err("error: --updated-from no se puede combinar con --selector".to_string());
        }
        if autostart {
            return Err("error: --updated-from no se puede combinar con --autostart".to_string());
        }
        if count.is_some() {
            return Err("error: --updated-from no se puede combinar con --count".to_string());
        }
        if pets.is_some() {
            return Err("error: --updated-from no se puede combinar con --pet".to_string());
        }
        return Ok(CliAction::Updated {
            from_pid,
            open_selector,
        });
    }

    if open_selector {
        return Err("error: --open-selector solo se puede usar con --updated-from".to_string());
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

fn parse_pid(raw: &str) -> Result<u32, String> {
    let invalid = || {
        format!(
            "error: valor inválido para --updated-from '{raw}': se esperaba un número de proceso"
        )
    };
    if raw.is_empty() || !raw.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(invalid());
    }
    let value: u32 = raw.parse().map_err(|_| invalid())?;
    if value == 0 {
        return Err(invalid());
    }
    Ok(value)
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
    fn parses_duck_pato_and_duck_alias_case_insensitively() {
        let action = parse(&["--pet", "pato,DUCK,Pato"]).expect("duck must parse");
        let CliAction::Run {
            pets: Some(pets), ..
        } = action
        else {
            panic!("expected --pet run action");
        };
        assert_eq!(pets, vec![Species::Duck, Species::Duck, Species::Duck]);
        assert_eq!(Species::Duck.keyword(), "pato");
        assert_eq!(Species::Duck.label(), "Pato");
    }

    #[test]
    fn parses_ace_case_insensitively() {
        let action = parse(&["--pet", "Ace"]).expect("Ace must parse");
        let CliAction::Run {
            pets: Some(pets), ..
        } = action
        else {
            panic!("expected --pet run action");
        };
        assert_eq!(pets, vec![Species::Ace]);
        assert_eq!(Species::Ace.keyword(), "ace");
        assert_eq!(Species::Ace.label(), "Ace");
        assert_eq!(
            parse(&["--pet", "gato,ACE,ace"]),
            Ok(CliAction::Run {
                count: None,
                pets: Some(vec![Species::Cat, Species::Ace, Species::Ace]),
            })
        );
    }

    #[test]
    fn parses_spiderman_and_spidey_alias_case_insensitively() {
        let valid = "gato, perro, vaca, caballo, pollo, luffy, zoro, sanji, tomoe, law, messi, cristiano, leclerc, pato, ace, spiderman, arbolito, asta";
        assert_eq!(SPECIES_HELP, valid);
        for raw in ["Spiderman", "SPIDERMAN", "spiderman", "Spidey", "spidey"] {
            let action = parse(&["--pet", raw]).unwrap_or_else(|error| panic!("{raw}: {error}"));
            let CliAction::Run {
                pets: Some(pets), ..
            } = action
            else {
                panic!("expected --pet run action for {raw}");
            };
            assert_eq!(pets, vec![Species::Spiderman], "{raw}");
        }
        assert_eq!(Species::Spiderman.keyword(), "spiderman");
        assert_eq!(Species::Spiderman.label(), "Spiderman");
        assert_eq!(
            parse(&["--pet", "gato,SPIDEY,spiderman"]),
            Ok(CliAction::Run {
                count: None,
                pets: Some(vec![Species::Cat, Species::Spiderman, Species::Spiderman]),
            })
        );
    }

    #[test]
    fn parses_asta_case_insensitively_and_in_a_pet_list() {
        let action = parse(&["--pet", "ASTA,asta"]).expect("Asta must parse");
        let CliAction::Run {
            pets: Some(pets), ..
        } = action
        else {
            panic!("expected --pet run action");
        };
        assert_eq!(pets, vec![Species::Asta, Species::Asta]);
        assert_eq!(Species::Asta.keyword(), "asta");
        assert_eq!(Species::Asta.label(), "Asta");
    }

    #[test]
    fn parses_arbolito_with_arbol_and_tree_aliases_case_insensitively() {
        for raw in ["Arbolito", "ARBOLITO", "arbolito", "Arbol", "ARBOL", "Tree", "TREE"] {
            let action = parse(&["--pet", raw]).unwrap_or_else(|error| panic!("{raw}: {error}"));
            let CliAction::Run {
                pets: Some(pets), ..
            } = action
            else {
                panic!("expected --pet run action for {raw}");
            };
            assert_eq!(pets, vec![Species::Arbolito], "{raw}");
        }
        assert_eq!(Species::Arbolito.keyword(), "arbolito");
        assert_eq!(Species::Arbolito.label(), "Arbolito");
        assert_eq!(
            parse(&["--pet", "gato,arbol,tree,arbolito"]),
            Ok(CliAction::Run {
                count: None,
                pets: Some(vec![
                    Species::Cat,
                    Species::Arbolito,
                    Species::Arbolito,
                    Species::Arbolito,
                ]),
            })
        );
    }

    #[test]
    fn rejects_unknown_species_with_exact_message() {
        let valid = "gato, perro, vaca, caballo, pollo, luffy, zoro, sanji, tomoe, law, messi, cristiano, leclerc, pato, ace, spiderman, arbolito, asta";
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
        let valid = "gato, perro, vaca, caballo, pollo, luffy, zoro, sanji, tomoe, law, messi, cristiano, leclerc, pato, ace, spiderman, arbolito, asta";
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
            "pato",
            "duck",
            "ace",
            "spiderman",
            "spidey",
            "arbolito",
            "arbol",
            "tree",
        ] {
            assert!(USAGE.contains(name), "usage must list {name}");
        }
        assert!(
            USAGE.contains("ronaldo"),
            "usage must document the ronaldo alias"
        );
    }

    #[test]
    fn parses_check_update_flag() {
        assert_eq!(parse(&["--check-update"]), Ok(CliAction::CheckUpdate));
        assert_eq!(
            parse(&["--check-update", "--count", "2"]),
            Err("error: --check-update no se puede combinar con otras opciones".to_string())
        );
    }

    #[test]
    fn parses_updated_from_pid() {
        assert_eq!(
            parse(&["--updated-from", "1234"]),
            Ok(CliAction::Updated {
                from_pid: 1234,
                open_selector: false,
            })
        );
        assert_eq!(
            parse(&["--updated-from"]),
            Err("error: --updated-from necesita un valor".to_string())
        );
        for bad in ["abc", "0", "-1", "+5", "4294967296", ""] {
            assert_eq!(
                parse(&["--updated-from", bad]),
                Err(format!(
                    "error: valor inválido para --updated-from '{bad}': se esperaba un número de proceso"
                )),
                "{bad}"
            );
        }
        assert_eq!(
            parse(&["--updated-from", "12", "--count", "2"]),
            Err("error: --updated-from no se puede combinar con --count".to_string())
        );
        assert_eq!(
            parse(&["--updated-from", "12", "--pet", "gato"]),
            Err("error: --updated-from no se puede combinar con --pet".to_string())
        );
        assert_eq!(
            parse(&["--updated-from", "12", "--selector"]),
            Err("error: --updated-from no se puede combinar con --selector".to_string())
        );
        assert_eq!(
            parse(&["--updated-from", "12", "--autostart"]),
            Err("error: --updated-from no se puede combinar con --autostart".to_string())
        );
    }

    #[test]
    fn parses_open_selector_only_with_updated_from() {
        assert_eq!(
            parse(&["--updated-from", "1234", "--open-selector"]),
            Ok(CliAction::Updated {
                from_pid: 1234,
                open_selector: true,
            })
        );
        assert_eq!(
            parse(&["--open-selector", "--updated-from", "1234"]),
            Ok(CliAction::Updated {
                from_pid: 1234,
                open_selector: true,
            })
        );
    }

    #[test]
    fn rejects_open_selector_without_updated_from() {
        assert_eq!(
            parse(&["--open-selector"]),
            Err("error: --open-selector solo se puede usar con --updated-from".to_string())
        );
        for args in [
            &["--open-selector", "--selector"][..],
            &["--open-selector", "--autostart"][..],
            &["--open-selector", "--count", "2"][..],
            &["--open-selector", "--pet", "gato"][..],
        ] {
            assert_eq!(
                parse(args),
                Err("error: --open-selector solo se puede usar con --updated-from".to_string()),
                "{args:?}"
            );
        }
        assert_eq!(
            parse(&["--check-update", "--open-selector"]),
            Err("error: --check-update no se puede combinar con otras opciones".to_string())
        );
        assert_eq!(
            parse(&["--version", "--open-selector"]),
            Err("error: --version no se puede combinar con otras opciones".to_string())
        );
    }

    #[test]
    fn updated_from_with_open_selector_still_rejects_other_options() {
        assert_eq!(
            parse(&["--updated-from", "12", "--open-selector", "--count", "2"]),
            Err("error: --updated-from no se puede combinar con --count".to_string())
        );
        assert_eq!(
            parse(&["--updated-from", "12", "--open-selector", "--pet", "gato"]),
            Err("error: --updated-from no se puede combinar con --pet".to_string())
        );
        assert_eq!(
            parse(&["--updated-from", "12", "--open-selector", "--selector"]),
            Err("error: --updated-from no se puede combinar con --selector".to_string())
        );
        assert_eq!(
            parse(&["--updated-from", "12", "--open-selector", "--autostart"]),
            Err("error: --updated-from no se puede combinar con --autostart".to_string())
        );
    }

    #[test]
    fn help_documents_update_options() {
        assert!(USAGE.contains("--check-update"));
        assert!(USAGE.contains("--updated-from"));
        assert!(USAGE.contains("--open-selector"));
        assert!(USAGE.contains("Buscar actualizaciones"));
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

    #[test]
    fn version_flag_prints_cli_version_output() {
        assert_eq!(parse(&["--version"]), Ok(CliAction::Version));
        assert_eq!(
            version_output(),
            format!("mascota-virtual {}\n", env!("CARGO_PKG_VERSION"))
        );
        assert!(USAGE.contains("--version"));
    }

    #[test]
    fn version_flag_rejects_combining_with_other_args() {
        for args in [
            &["--version", "--count", "2"][..],
            &["--selector", "--version"][..],
            &["--version", "--pet", "gato"][..],
            &["--version", "--autostart"][..],
            &["--version", "--updated-from", "12"][..],
            &["--version", "--check-update"][..],
            &["--version", "--help"][..],
            &["--version", "extra"][..],
        ] {
            assert_eq!(
                parse(args),
                Err("error: --version no se puede combinar con otras opciones".to_string()),
                "{args:?}"
            );
        }
    }
}
