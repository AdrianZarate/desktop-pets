use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::sprite::Species;

pub const MAX_PER_SPECIES: usize = 10;
pub const MAX_TOTAL: usize = 32;
pub const CONFIG_DIR_NAME: &str = "mascota-virtual";
pub const CONFIG_FILE_NAME: &str = "config.json";
pub const CONFIG_DIR_ENV: &str = "MASCOTA_VIRTUAL_CONFIG_DIR";
const TEMP_FILE_NAME: &str = "config.json.tmp";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DuckPosition {
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Selection {
    #[serde(default)]
    pub cat: usize,
    #[serde(default)]
    pub dog: usize,
    #[serde(default)]
    pub cow: usize,
    #[serde(default)]
    pub horse: usize,
    #[serde(default)]
    pub chicken: usize,
    #[serde(default)]
    pub luffy: usize,
    #[serde(default)]
    pub zoro: usize,
    #[serde(default)]
    pub sanji: usize,
    #[serde(default)]
    pub tomoe: usize,
    #[serde(default)]
    pub law: usize,
    #[serde(default)]
    pub messi: usize,
    #[serde(default)]
    pub cristiano: usize,
    #[serde(default)]
    pub leclerc: usize,
    #[serde(default, alias = "duck")]
    pub pato: usize,
    #[serde(default)]
    pub ace: usize,
    #[serde(default)]
    pub spiderman: usize,
    /// Arbolito count. Defaults to zero so older config files keep loading.
    #[serde(default, alias = "arbol", alias = "tree")]
    pub arbolito: usize,
    #[serde(default)]
    pub asta: usize,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub duck_positions: Vec<DuckPosition>,
    /// One saved position per Arbolito, so it stays where it was left.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub arbolito_positions: Vec<DuckPosition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub install_prompt_declined_for: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct SelectionDiff {
    pub remove: [usize; Species::COUNT],
    pub spawn: [usize; Species::COUNT],
}

impl Default for Selection {
    fn default() -> Self {
        Self {
            cat: 1,
            dog: 0,
            cow: 0,
            horse: 0,
            chicken: 0,
            luffy: 0,
            zoro: 0,
            sanji: 0,
            tomoe: 0,
            law: 0,
            messi: 0,
            cristiano: 0,
            leclerc: 0,
            pato: 0,
            ace: 0,
            spiderman: 0,
            arbolito: 0,
            asta: 0,
            duck_positions: Vec::new(),
            arbolito_positions: Vec::new(),
            install_prompt_declined_for: None,
        }
    }
}

impl Selection {
    pub fn count(&self, species: Species) -> usize {
        match species {
            Species::Cat => self.cat,
            Species::Dog => self.dog,
            Species::Cow => self.cow,
            Species::Horse => self.horse,
            Species::Chicken => self.chicken,
            Species::Luffy => self.luffy,
            Species::Zoro => self.zoro,
            Species::Sanji => self.sanji,
            Species::Tomoe => self.tomoe,
            Species::Law => self.law,
            Species::Messi => self.messi,
            Species::Cristiano => self.cristiano,
            Species::Leclerc => self.leclerc,
            Species::Duck => self.pato,
            Species::Ace => self.ace,
            Species::Spiderman => self.spiderman,
            Species::Arbolito => self.arbolito,
            Species::Asta => self.asta,
        }
    }

    fn set_count(&mut self, species: Species, value: usize) {
        match species {
            Species::Cat => self.cat = value,
            Species::Dog => self.dog = value,
            Species::Cow => self.cow = value,
            Species::Horse => self.horse = value,
            Species::Chicken => self.chicken = value,
            Species::Luffy => self.luffy = value,
            Species::Zoro => self.zoro = value,
            Species::Sanji => self.sanji = value,
            Species::Tomoe => self.tomoe = value,
            Species::Law => self.law = value,
            Species::Messi => self.messi = value,
            Species::Cristiano => self.cristiano = value,
            Species::Leclerc => self.leclerc = value,
            Species::Duck => self.pato = value,
            Species::Ace => self.ace = value,
            Species::Spiderman => self.spiderman = value,
            Species::Arbolito => self.arbolito = value,
            Species::Asta => self.asta = value,
        }
    }

    pub fn total(&self) -> usize {
        Species::ALL
            .iter()
            .map(|species| self.count(*species))
            .sum()
    }

    pub fn can_add(&self, species: Species) -> bool {
        self.count(species) < MAX_PER_SPECIES && self.total() < MAX_TOTAL
    }

    pub fn add(&mut self, species: Species) -> bool {
        if !self.can_add(species) {
            return false;
        }
        let count = self.count(species);
        self.set_count(species, count + 1);
        true
    }

    pub fn remove(&mut self, species: Species) -> bool {
        let count = self.count(species);
        if count == 0 {
            return false;
        }
        self.set_count(species, count - 1);
        true
    }

    pub fn from_species<I>(species: I) -> Self
    where
        I: IntoIterator<Item = Species>,
    {
        let mut selection = Selection {
            cat: 0,
            dog: 0,
            cow: 0,
            horse: 0,
            chicken: 0,
            luffy: 0,
            zoro: 0,
            sanji: 0,
            tomoe: 0,
            law: 0,
            messi: 0,
            cristiano: 0,
            leclerc: 0,
            pato: 0,
            ace: 0,
            spiderman: 0,
            arbolito: 0,
            asta: 0,
            duck_positions: Vec::new(),
            arbolito_positions: Vec::new(),
            install_prompt_declined_for: None,
        };
        for species in species {
            let count = selection.count(species) + 1;
            selection.set_count(species, count);
        }
        selection
    }

    pub fn sanitized(mut self) -> Self {
        for species in Species::ALL {
            let count = self.count(species).min(MAX_PER_SPECIES);
            self.set_count(species, count);
        }
        let mut excess = self.total().saturating_sub(MAX_TOTAL);
        for species in Species::ALL.iter().rev() {
            if excess == 0 {
                break;
            }
            let count = self.count(*species);
            let remove = count.min(excess);
            self.set_count(*species, count - remove);
            excess -= remove;
        }
        self
    }

    pub fn species_list(&self) -> Vec<Species> {
        let mut pets = Vec::with_capacity(self.total());
        for species in Species::ALL {
            for _ in 0..self.count(species) {
                pets.push(species);
            }
        }
        pets
    }
}

pub fn resolve_config_dir(
    env_override: Option<&OsStr>,
    appdata: Option<&OsStr>,
) -> Option<PathBuf> {
    if let Some(dir) = env_override.filter(|value| !value.is_empty()) {
        return Some(PathBuf::from(dir));
    }
    appdata
        .filter(|value| !value.is_empty())
        .map(|base| PathBuf::from(base).join(CONFIG_DIR_NAME))
}

fn resolve_config_dir_for_runtime(
    env_override: Option<&OsStr>,
    appdata: Option<&OsStr>,
) -> Option<PathBuf> {
    #[cfg(test)]
    {
        let _ = appdata;
        // Never fall back to the real %APPDATA% config during tests; only an
        // explicit override (pointing at a temp dir) is honored.
        resolve_config_dir(env_override, None)
    }
    #[cfg(not(test))]
    {
        resolve_config_dir(env_override, appdata)
    }
}

pub fn config_dir() -> Option<PathBuf> {
    resolve_config_dir_for_runtime(
        std::env::var_os(CONFIG_DIR_ENV).as_deref(),
        std::env::var_os("APPDATA").as_deref(),
    )
}

pub fn load_from_dir(dir: &Path) -> Selection {
    let path = dir.join(CONFIG_FILE_NAME);
    let Ok(text) = fs::read_to_string(path) else {
        return Selection::default();
    };
    let Ok(parsed) = serde_json::from_str::<Selection>(&text) else {
        return Selection::default();
    };
    parsed.sanitized()
}

pub fn save_to_dir(dir: &Path, selection: &Selection) -> Result<(), String> {
    let selection = selection.clone().sanitized();
    fs::create_dir_all(dir).map_err(|error| format!("create config dir failed: {error}"))?;
    let json = serde_json::to_vec_pretty(&selection)
        .map_err(|error| format!("serialize config failed: {error}"))?;
    let temp_path = dir.join(TEMP_FILE_NAME);
    fs::write(&temp_path, json).map_err(|error| format!("write config failed: {error}"))?;
    fs::rename(&temp_path, dir.join(CONFIG_FILE_NAME))
        .map_err(|error| format!("replace config failed: {error}"))?;
    Ok(())
}

pub fn load_selection() -> Selection {
    match config_dir() {
        Some(dir) => load_from_dir(&dir),
        None => Selection::default(),
    }
}

pub fn save_selection(selection: &Selection) -> Result<(), String> {
    let dir = config_dir().ok_or_else(|| "cannot determine config directory".to_string())?;
    save_to_dir(&dir, selection)
}

pub fn record_install_decline_in_dir(dir: &Path, exe_key: &str) -> Result<(), String> {
    let mut selection = match fs::read_to_string(dir.join(CONFIG_FILE_NAME)) {
        Ok(text) => match serde_json::from_str::<Selection>(&text) {
            Ok(parsed) => parsed.sanitized(),
            Err(_) => return Ok(()),
        },
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Selection::default(),
        Err(_) => return Ok(()),
    };
    selection.install_prompt_declined_for = Some(exe_key.to_string());
    save_to_dir(dir, &selection)
}

pub fn record_install_decline(exe_key: &str) -> Result<(), String> {
    let dir = config_dir().ok_or_else(|| "cannot determine config directory".to_string())?;
    record_install_decline_in_dir(&dir, exe_key)
}

pub fn install_declined_for(selection: &Selection, normalized_exe: &str) -> bool {
    selection.install_prompt_declined_for.as_deref() == Some(normalized_exe)
}

pub fn update_decline_key(normalized_exe: &str, version: &str) -> String {
    format!("{normalized_exe}\n{version}")
}

/// Selection to persist before a self-update restart, or `None` when saving
/// would drop running pets or overwrite the saved configuration with nothing.
pub fn update_save_selection(running: &Selection) -> Option<Selection> {
    if running.total() == 0 {
        return None;
    }
    if running.total() > MAX_TOTAL
        || Species::ALL
            .iter()
            .any(|species| running.count(*species) > MAX_PER_SPECIES)
    {
        return None;
    }
    Some(running.clone().sanitized())
}

pub fn diff_selection(current: &[Species], desired: &Selection) -> SelectionDiff {
    let mut current_counts = [0usize; Species::COUNT];
    for species in current {
        current_counts[species.index()] += 1;
    }
    let mut diff = SelectionDiff::default();
    for species in Species::ALL {
        let index = species.index();
        let have = current_counts[index];
        let want = desired.count(species);
        diff.remove[index] = have.saturating_sub(want);
        diff.spawn[index] = want.saturating_sub(have);
    }
    diff
}

pub fn removal_indices(current: &[Species], desired: &Selection) -> Vec<usize> {
    let mut kept = [0usize; Species::COUNT];
    let mut indices = Vec::new();
    for (index, species) in current.iter().enumerate() {
        let slot = species.index();
        if kept[slot] < desired.count(*species) {
            kept[slot] += 1;
        } else {
            indices.push(index);
        }
    }
    indices
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::Path;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(label: &str) -> Self {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let seq = NEXT.fetch_add(1, Ordering::Relaxed);
            let dir = std::env::temp_dir().join(format!(
                "mascota-virtual-{label}-{}-{nanos}-{seq}",
                std::process::id()
            ));
            fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn from_species_counts_every_species_exactly() {
        let selection =
            Selection::from_species([Species::Cat, Species::Cat, Species::Dog, Species::Leclerc]);
        assert_eq!(selection.cat, 2);
        assert_eq!(selection.dog, 1);
        assert_eq!(selection.leclerc, 1);
        assert_eq!(selection.cow, 0);
        assert_eq!(selection.total(), 4);
        assert_eq!(Selection::from_species([]).total(), 0);
    }

    #[test]
    fn default_selection_is_one_cat() {
        let selection = Selection::default();
        assert_eq!(selection.cat, 1);
        assert_eq!(selection.dog, 0);
        assert_eq!(selection.cow, 0);
        assert_eq!(selection.horse, 0);
        assert_eq!(selection.chicken, 0);
        let luffy = Species::from_keyword("luffy").expect("luffy species");
        let zoro = Species::from_keyword("zoro").expect("zoro species");
        assert_eq!(selection.count(luffy), 0);
        assert_eq!(selection.count(zoro), 0);
        assert_eq!(selection.total(), 1);
    }

    #[test]
    fn old_config_without_new_keys_defaults_luffy_and_zoro_to_zero() {
        let temp = TempDir::new("oldconfig");
        fs::write(
            temp.path().join(CONFIG_FILE_NAME),
            r#"{"cat":2,"dog":1,"cow":0,"horse":0,"chicken":0}"#,
        )
        .unwrap();
        let loaded = load_from_dir(temp.path());
        let luffy = Species::from_keyword("luffy").expect("luffy species");
        let zoro = Species::from_keyword("zoro").expect("zoro species");
        assert_eq!(loaded.count(Species::Cat), 2);
        assert_eq!(loaded.count(Species::Dog), 1);
        assert_eq!(loaded.count(luffy), 0);
        assert_eq!(loaded.count(zoro), 0);
        assert_eq!(loaded.total(), 3);
    }

    #[test]
    fn new_character_keys_round_trip_through_json() {
        let temp = TempDir::new("newchars");
        let luffy = Species::from_keyword("luffy").expect("luffy species");
        let zoro = Species::from_keyword("zoro").expect("zoro species");
        let mut selection = Selection::default();
        assert!(selection.remove(Species::Cat));
        assert!(selection.add(luffy));
        assert!(selection.add(luffy));
        assert!(selection.add(zoro));
        save_to_dir(temp.path(), &selection).unwrap();
        let text = fs::read_to_string(temp.path().join(CONFIG_FILE_NAME)).unwrap();
        assert!(text.contains("\"luffy\": 2"), "json: {text}");
        assert!(text.contains("\"zoro\": 1"), "json: {text}");
        let loaded = load_from_dir(temp.path());
        assert_eq!(loaded, selection);
        assert_eq!(loaded.count(luffy), 2);
        assert_eq!(loaded.count(zoro), 1);
    }

    #[test]
    fn diff_and_removal_indices_handle_new_characters() {
        let luffy = Species::from_keyword("luffy").expect("luffy species");
        let zoro = Species::from_keyword("zoro").expect("zoro species");
        let current = vec![Species::Cat, luffy, zoro, zoro];
        let mut desired = Selection::default();
        assert!(desired.add(luffy));
        let diff = diff_selection(&current, &desired);
        assert_eq!(diff.remove[luffy.index()], 0);
        assert_eq!(diff.remove[zoro.index()], 2);
        assert_eq!(diff.remove[Species::Cat.index()], 0);
        assert_eq!(diff.spawn[luffy.index()], 0);
        let mut desired_more = desired.clone();
        assert!(desired_more.add(luffy));
        assert!(desired_more.add(zoro));
        let diff_more = diff_selection(&current, &desired_more);
        assert_eq!(diff_more.spawn[luffy.index()], 1);
        assert_eq!(diff_more.spawn[zoro.index()], 0);
        assert_eq!(diff_more.remove[zoro.index()], 1);
        assert_eq!(removal_indices(&current, &desired), vec![2, 3]);
    }

    #[test]
    fn selection_round_trips_through_json() {
        let selection = Selection {
            cat: 2,
            dog: 1,
            cow: 0,
            horse: 3,
            chicken: 4,
            luffy: 2,
            zoro: 1,
            sanji: 0,
            tomoe: 0,
            law: 0,
            messi: 0,
            cristiano: 0,
            leclerc: 0,
            pato: 0,
            ace: 0,
            spiderman: 0,
            arbolito: 0,
            asta: 0,
            duck_positions: Vec::new(),
            arbolito_positions: Vec::new(),
            install_prompt_declined_for: None,
        };
        let json = serde_json::to_string(&selection).unwrap();
        let decoded: Selection = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded, selection);
        assert!(json.contains("\"cat\":2"));
        assert!(json.contains("\"luffy\":2"));
        assert!(json.contains("\"zoro\":1"));
    }

    #[test]
    fn missing_config_falls_back_to_default() {
        let temp = TempDir::new("missing");
        assert_eq!(load_from_dir(temp.path()), Selection::default());
    }

    #[test]
    fn corrupt_config_falls_back_to_default() {
        let temp = TempDir::new("corrupt");
        fs::write(temp.path().join(CONFIG_FILE_NAME), "{not valid json").unwrap();
        assert_eq!(load_from_dir(temp.path()), Selection::default());

        fs::write(temp.path().join(CONFIG_FILE_NAME), r#"{"cat":"many"}"#).unwrap();
        assert_eq!(load_from_dir(temp.path()), Selection::default());
    }

    #[test]
    fn loaded_selection_is_clamped() {
        let temp = TempDir::new("clampload");
        fs::write(
            temp.path().join(CONFIG_FILE_NAME),
            r#"{"cat":99,"dog":99,"cow":99,"horse":99,"chicken":99,"luffy":99,"zoro":99}"#,
        )
        .unwrap();
        let loaded = load_from_dir(temp.path());
        assert_eq!(
            loaded,
            Selection {
                cat: 10,
                dog: 10,
                cow: 10,
                horse: 2,
                chicken: 0,
                luffy: 0,
                zoro: 0,
                sanji: 0,
                tomoe: 0,
                law: 0,
                messi: 0,
                cristiano: 0,
                leclerc: 0,
                pato: 0,
                ace: 0,
                spiderman: 0,
                arbolito: 0,
                asta: 0,
                duck_positions: Vec::new(),
                arbolito_positions: Vec::new(),
                install_prompt_declined_for: None,
            }
        );
    }

    #[test]
    fn save_creates_dir_and_replaces_atomically() {
        let temp = TempDir::new("save");
        let dir = temp.path().join("nested").join("mascota-virtual");
        let first = Selection {
            cat: 2,
            dog: 1,
            cow: 0,
            horse: 0,
            chicken: 0,
            luffy: 0,
            zoro: 0,
            sanji: 0,
            tomoe: 0,
            law: 0,
            messi: 0,
            cristiano: 0,
            leclerc: 0,
            pato: 0,
            ace: 0,
            spiderman: 0,
            arbolito: 0,
            asta: 0,
            duck_positions: Vec::new(),
            arbolito_positions: Vec::new(),
            install_prompt_declined_for: None,
        };
        save_to_dir(&dir, &first).unwrap();
        assert_eq!(load_from_dir(&dir), first);
        let entries = dir_entries(&dir);
        assert_eq!(entries, vec![CONFIG_FILE_NAME.to_string()]);

        let second = Selection {
            cat: 0,
            dog: 3,
            cow: 0,
            horse: 0,
            chicken: 1,
            luffy: 0,
            zoro: 0,
            sanji: 0,
            tomoe: 0,
            law: 0,
            messi: 0,
            cristiano: 0,
            leclerc: 0,
            pato: 0,
            ace: 0,
            spiderman: 0,
            arbolito: 0,
            asta: 0,
            duck_positions: Vec::new(),
            arbolito_positions: Vec::new(),
            install_prompt_declined_for: None,
        };
        save_to_dir(&dir, &second).unwrap();
        assert_eq!(load_from_dir(&dir), second);
        let entries = dir_entries(&dir);
        assert_eq!(entries, vec![CONFIG_FILE_NAME.to_string()]);
    }

    fn dir_entries(dir: &Path) -> Vec<String> {
        fs::read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect()
    }

    #[test]
    fn counters_clamp_per_species_and_total() {
        let mut selection = Selection {
            cat: 0,
            dog: 0,
            cow: 0,
            horse: 0,
            chicken: 0,
            luffy: 0,
            zoro: 0,
            sanji: 0,
            tomoe: 0,
            law: 0,
            messi: 0,
            cristiano: 0,
            leclerc: 0,
            pato: 0,
            ace: 0,
            spiderman: 0,
            arbolito: 0,
            asta: 0,
            duck_positions: Vec::new(),
            arbolito_positions: Vec::new(),
            install_prompt_declined_for: None,
        };
        for _ in 0..10 {
            assert!(selection.add(Species::Cat));
        }
        assert_eq!(selection.count(Species::Cat), 10);
        assert!(!selection.add(Species::Cat));
        assert!(!selection.can_add(Species::Cat));
        assert_eq!(selection.count(Species::Cat), 10);

        assert!(selection.remove(Species::Cat));
        assert_eq!(selection.count(Species::Cat), 9);
        assert!(selection.add(Species::Cat));

        for _ in 0..10 {
            selection.add(Species::Dog);
        }
        for _ in 0..10 {
            selection.add(Species::Cow);
        }
        selection.add(Species::Horse);
        selection.add(Species::Horse);
        assert_eq!(selection.total(), 32);
        assert!(!selection.add(Species::Horse));
        assert!(!selection.add(Species::Chicken));
        assert!(!selection.can_add(Species::Chicken));

        assert!(selection.remove(Species::Cat));
        assert!(selection.add(Species::Chicken));
        assert_eq!(selection.total(), 32);

        let mut empty = Selection {
            cat: 0,
            dog: 0,
            cow: 0,
            horse: 0,
            chicken: 0,
            luffy: 0,
            zoro: 0,
            sanji: 0,
            tomoe: 0,
            law: 0,
            messi: 0,
            cristiano: 0,
            leclerc: 0,
            pato: 0,
            ace: 0,
            spiderman: 0,
            arbolito: 0,
            asta: 0,
            duck_positions: Vec::new(),
            arbolito_positions: Vec::new(),
            install_prompt_declined_for: None,
        };
        assert!(!empty.remove(Species::Cat));
        assert_eq!(empty.count(Species::Cat), 0);
    }

    #[test]
    fn species_list_matches_counts() {
        let selection = Selection {
            cat: 2,
            dog: 0,
            cow: 1,
            horse: 0,
            chicken: 3,
            luffy: 0,
            zoro: 0,
            sanji: 0,
            tomoe: 0,
            law: 0,
            messi: 0,
            cristiano: 0,
            leclerc: 0,
            pato: 0,
            ace: 0,
            spiderman: 0,
            arbolito: 0,
            asta: 0,
            duck_positions: Vec::new(),
            arbolito_positions: Vec::new(),
            install_prompt_declined_for: None,
        };
        assert_eq!(
            selection.species_list(),
            vec![
                Species::Cat,
                Species::Cat,
                Species::Cow,
                Species::Chicken,
                Species::Chicken,
                Species::Chicken,
            ]
        );
    }

    #[test]
    fn config_dir_prefers_env_then_appdata() {
        assert_eq!(
            resolve_config_dir(
                Some(OsStr::new("C:\\custom")),
                Some(OsStr::new("C:\\appdata"))
            ),
            Some(PathBuf::from("C:\\custom"))
        );
        assert_eq!(
            resolve_config_dir(None, Some(OsStr::new("C:\\appdata"))),
            Some(PathBuf::from("C:\\appdata").join(CONFIG_DIR_NAME))
        );
        assert_eq!(resolve_config_dir(Some(OsStr::new("")), None), None);
        assert_eq!(resolve_config_dir(None, None), None);
    }

    #[test]
    fn diff_reports_remove_and_spawn_per_species() {
        let current = vec![
            Species::Cat,
            Species::Cat,
            Species::Dog,
            Species::Dog,
            Species::Dog,
        ];
        let desired = Selection {
            cat: 1,
            dog: 1,
            cow: 2,
            horse: 0,
            chicken: 0,
            luffy: 0,
            zoro: 0,
            sanji: 0,
            tomoe: 0,
            law: 0,
            messi: 0,
            cristiano: 0,
            leclerc: 0,
            pato: 0,
            ace: 0,
            spiderman: 0,
            arbolito: 0,
            asta: 0,
            duck_positions: Vec::new(),
            arbolito_positions: Vec::new(),
            install_prompt_declined_for: None,
        };
        assert_eq!(
            diff_selection(&current, &desired),
            SelectionDiff {
                remove: [1, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
                spawn: [0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            }
        );
        let same = diff_selection(
            &current,
            &Selection {
                cat: 2,
                dog: 3,
                cow: 0,
                horse: 0,
                chicken: 0,
                luffy: 0,
                zoro: 0,
                sanji: 0,
                tomoe: 0,
                law: 0,
                messi: 0,
                cristiano: 0,
                leclerc: 0,
                pato: 0,
                ace: 0,
                spiderman: 0,
                arbolito: 0,
                asta: 0,
                duck_positions: Vec::new(),
                arbolito_positions: Vec::new(),
                install_prompt_declined_for: None,
            },
        );
        assert_eq!(same, SelectionDiff::default());
        let all_gone = diff_selection(
            &current,
            &Selection {
                cat: 0,
                dog: 0,
                cow: 0,
                horse: 0,
                chicken: 0,
                luffy: 0,
                zoro: 0,
                sanji: 0,
                tomoe: 0,
                law: 0,
                messi: 0,
                cristiano: 0,
                leclerc: 0,
                pato: 0,
                ace: 0,
                spiderman: 0,
                arbolito: 0,
                asta: 0,
                duck_positions: Vec::new(),
                arbolito_positions: Vec::new(),
                install_prompt_declined_for: None,
            },
        );
        assert_eq!(
            all_gone.remove,
            [2, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
        );
        assert_eq!(all_gone.spawn, [0; 18]);
    }

    #[test]
    fn removal_indices_keeps_first_pets_of_each_species() {
        let current = vec![
            Species::Cat,
            Species::Dog,
            Species::Cat,
            Species::Dog,
            Species::Cat,
        ];
        let desired = Selection {
            cat: 1,
            dog: 1,
            cow: 0,
            horse: 0,
            chicken: 0,
            luffy: 0,
            zoro: 0,
            sanji: 0,
            tomoe: 0,
            law: 0,
            messi: 0,
            cristiano: 0,
            leclerc: 0,
            pato: 0,
            ace: 0,
            spiderman: 0,
            arbolito: 0,
            asta: 0,
            duck_positions: Vec::new(),
            arbolito_positions: Vec::new(),
            install_prompt_declined_for: None,
        };
        assert_eq!(removal_indices(&current, &desired), vec![2, 3, 4]);
    }

    #[test]
    fn old_config_with_seven_keys_keeps_loading_and_new_characters_default_to_zero() {
        let temp = TempDir::new("old7keys");
        fs::write(
            temp.path().join(CONFIG_FILE_NAME),
            r#"{"cat":2,"dog":1,"cow":0,"horse":0,"chicken":0,"luffy":1,"zoro":0}"#,
        )
        .unwrap();
        let loaded = load_from_dir(temp.path());
        assert_eq!(loaded.count(Species::Cat), 2);
        assert_eq!(loaded.count(Species::Dog), 1);
        assert_eq!(loaded.count(Species::Luffy), 1);
        for species in [
            Species::Sanji,
            Species::Tomoe,
            Species::Law,
            Species::Messi,
            Species::Cristiano,
            Species::Leclerc,
        ] {
            assert_eq!(loaded.count(species), 0, "{species:?} defaults to zero");
        }
        assert_eq!(loaded.total(), 4);
    }

    #[test]
    fn six_new_character_keys_round_trip_through_json() {
        let temp = TempDir::new("new6keys");
        let mut selection = Selection::default();
        assert!(selection.remove(Species::Cat));
        for (species, count) in [
            (Species::Sanji, 1),
            (Species::Tomoe, 2),
            (Species::Law, 1),
            (Species::Messi, 1),
            (Species::Cristiano, 2),
            (Species::Leclerc, 3),
        ] {
            for _ in 0..count {
                assert!(selection.add(species));
            }
        }
        assert_eq!(selection.total(), 10);
        save_to_dir(temp.path(), &selection).unwrap();
        let text = fs::read_to_string(temp.path().join(CONFIG_FILE_NAME)).unwrap();
        for key in ["sanji", "tomoe", "law", "messi", "cristiano", "leclerc"] {
            assert!(
                text.contains(&format!("\"{key}\":")),
                "json missing {key}: {text}"
            );
        }
        let loaded = load_from_dir(temp.path());
        assert_eq!(loaded, selection);
        assert_eq!(loaded.count(Species::Leclerc), 3);
        assert_eq!(loaded.count(Species::Cristiano), 2);
    }

    #[test]
    fn diff_and_removal_indices_cover_new_characters() {
        let current = vec![
            Species::Cat,
            Species::Leclerc,
            Species::Leclerc,
            Species::Sanji,
        ];
        let mut desired = Selection::default();
        assert!(desired.remove(Species::Cat));
        assert!(desired.add(Species::Sanji));
        assert!(desired.add(Species::Cristiano));
        assert!(desired.add(Species::Cristiano));
        let diff = diff_selection(&current, &desired);
        assert_eq!(diff.remove[Species::Leclerc.index()], 2);
        assert_eq!(diff.remove[Species::Cat.index()], 1);
        assert_eq!(diff.spawn[Species::Cristiano.index()], 2);
        assert_eq!(diff.spawn[Species::Sanji.index()], 0);
        assert_eq!(removal_indices(&current, &desired), vec![0, 1, 2]);
    }

    #[test]
    fn test_build_config_dir_ignores_real_appdata() {
        let real = OsStr::new(r"C:\Users\someone\AppData\Roaming");
        assert_eq!(resolve_config_dir_for_runtime(None, Some(real)), None);
        assert_eq!(
            resolve_config_dir_for_runtime(Some(OsStr::new(r"C:\temp\cfg")), Some(real)),
            Some(PathBuf::from(r"C:\temp\cfg"))
        );
    }

    #[test]
    fn update_save_selection_refuses_empty_running_selection() {
        let empty = Selection::from_species([]);
        assert_eq!(update_save_selection(&empty), None);
    }

    #[test]
    fn update_save_selection_keeps_all_running_pets_when_within_caps() {
        let running = Selection::from_species([Species::Cat, Species::Dog, Species::Dog]);
        assert_eq!(update_save_selection(&running), Some(running));
    }

    #[test]
    fn update_save_selection_refuses_running_pets_above_config_caps() {
        let too_many_same =
            Selection::from_species(std::iter::repeat_n(Species::Cat, MAX_PER_SPECIES + 1));
        assert_eq!(update_save_selection(&too_many_same), None);

        let mut list = Vec::new();
        for species in [Species::Cat, Species::Dog, Species::Cow] {
            list.extend(std::iter::repeat_n(species, MAX_PER_SPECIES));
        }
        list.extend(std::iter::repeat_n(
            Species::Horse,
            MAX_TOTAL - 3 * MAX_PER_SPECIES + 1,
        ));
        let too_many_total = Selection::from_species(list);
        assert!(too_many_total.total() > MAX_TOTAL);
        assert_eq!(update_save_selection(&too_many_total), None);
    }

    #[test]
    fn old_config_without_install_decline_keeps_loading() {
        let temp = TempDir::new("olddecline");
        fs::write(temp.path().join(CONFIG_FILE_NAME), r#"{"cat":2,"dog":1}"#).unwrap();
        let loaded = load_from_dir(temp.path());
        assert_eq!(loaded.count(Species::Cat), 2);
        assert_eq!(loaded.install_prompt_declined_for, None);
    }

    #[test]
    fn install_decline_round_trips_and_is_omitted_when_none() {
        let temp = TempDir::new("decline");
        let selection = Selection::from_species([Species::Cat, Species::Dog]);
        assert!(selection.install_prompt_declined_for.is_none());
        save_to_dir(temp.path(), &selection).unwrap();
        let text = fs::read_to_string(temp.path().join(CONFIG_FILE_NAME)).unwrap();
        assert!(
            !text.contains("install_prompt_declined_for"),
            "none must not be serialized: {text}"
        );
        record_install_decline_in_dir(temp.path(), r"c:\downloads\mascota-virtual.exe").unwrap();
        let loaded = load_from_dir(temp.path());
        assert_eq!(
            loaded.install_prompt_declined_for.as_deref(),
            Some(r"c:\downloads\mascota-virtual.exe")
        );
        assert_eq!(loaded.count(Species::Cat), 1);
        assert_eq!(loaded.count(Species::Dog), 1);
    }

    #[test]
    fn decline_does_not_overwrite_corrupt_or_unreadable_config() {
        let temp = TempDir::new("corruptdecline");
        let path = temp.path().join(CONFIG_FILE_NAME);
        let key = "c:/x.exe";
        fs::write(&path, "{not valid json").unwrap();
        assert!(record_install_decline_in_dir(temp.path(), key).is_ok());
        assert_eq!(fs::read_to_string(&path).unwrap(), "{not valid json");
        fs::remove_file(&path)
            .and_then(|_| fs::create_dir(&path))
            .unwrap();
        assert!(record_install_decline_in_dir(temp.path(), key).is_ok() && path.is_dir());
        fs::remove_dir(&path).unwrap();
        record_install_decline_in_dir(temp.path(), key).unwrap();
        let loaded = load_from_dir(temp.path());
        assert_eq!(loaded.install_prompt_declined_for.as_deref(), Some(key));
    }

    #[test]
    fn update_decline_key_is_path_and_version_scoped_with_backward_compat() {
        let p = r"c:\downloads\mascota-virtual.exe";
        let mut s = Selection::from_species([Species::Cat]);
        s.install_prompt_declined_for = Some(p.to_string());
        assert!(install_declined_for(&s, p));
        let k = update_decline_key(p, "v0.1.3");
        s.install_prompt_declined_for = Some(k.clone());
        assert!(install_declined_for(&s, &k));
        assert!(!install_declined_for(&s, &update_decline_key(p, "v0.1.4")));
    }
    #[test]
    fn old_config_without_pato_and_duck_positions_keeps_loading() {
        let temp = TempDir::new("oldduck");
        fs::write(
            temp.path().join(CONFIG_FILE_NAME),
            r#"{"cat":2,"dog":1,"cow":0,"horse":0,"chicken":0,"luffy":1,"zoro":0,"sanji":0,"tomoe":0,"law":0,"messi":0,"cristiano":0,"leclerc":0}"#,
        )
        .unwrap();
        let loaded = load_from_dir(temp.path());
        assert_eq!(loaded.count(Species::Cat), 2);
        assert_eq!(loaded.count(Species::Duck), 0);
        assert!(loaded.duck_positions.is_empty());
        assert_eq!(loaded.total(), 4);
    }

    #[test]
    fn duck_count_and_positions_round_trip_through_json() {
        let temp = TempDir::new("duckpositions");
        let mut selection = Selection::from_species([Species::Duck, Species::Duck]);
        assert_eq!(selection.count(Species::Duck), 2);
        selection.duck_positions = vec![
            DuckPosition { x: 120, y: 340 },
            DuckPosition { x: -40, y: 520 },
        ];
        save_to_dir(temp.path(), &selection).unwrap();
        let text = fs::read_to_string(temp.path().join(CONFIG_FILE_NAME)).unwrap();
        assert!(text.contains("\"pato\": 2"), "json: {text}");
        assert!(text.contains("\"duck_positions\""), "json: {text}");
        let loaded = load_from_dir(temp.path());
        assert_eq!(loaded, selection);
        assert_eq!(
            loaded.duck_positions,
            vec![
                DuckPosition { x: 120, y: 340 },
                DuckPosition { x: -40, y: 520 }
            ]
        );
    }

    #[test]
    fn duck_count_without_saved_position_loads_and_accepts_duck_alias() {
        let temp = TempDir::new("duckalias");
        fs::write(temp.path().join(CONFIG_FILE_NAME), r#"{"pato":1}"#).unwrap();
        let loaded = load_from_dir(temp.path());
        assert_eq!(loaded.count(Species::Duck), 1);
        assert!(loaded.duck_positions.is_empty());
        fs::write(temp.path().join(CONFIG_FILE_NAME), r#"{"duck":2}"#).unwrap();
        let aliased = load_from_dir(temp.path());
        assert_eq!(aliased.count(Species::Duck), 2);
        assert!(aliased.duck_positions.is_empty());
    }

    #[test]
    fn ace_key_round_trips_and_old_config_without_ace_keeps_loading() {
        let temp = TempDir::new("aceconfig");
        fs::write(
            temp.path().join(CONFIG_FILE_NAME),
            r#"{"cat":2,"dog":1,"pato":1}"#,
        )
        .unwrap();
        let old = load_from_dir(temp.path());
        assert_eq!(old.count(Species::Cat), 2);
        assert_eq!(old.count(Species::Dog), 1);
        assert_eq!(old.count(Species::Duck), 1);
        assert_eq!(
            old.count(Species::Ace),
            0,
            "old config without ace loads Ace as 0"
        );

        let mut selection = Selection::default();
        assert!(selection.remove(Species::Cat));
        assert!(selection.add(Species::Ace));
        assert!(selection.add(Species::Ace));
        assert!(selection.add(Species::Ace));
        save_to_dir(temp.path(), &selection).unwrap();
        let text = fs::read_to_string(temp.path().join(CONFIG_FILE_NAME)).unwrap();
        assert!(text.contains("\"ace\": 3"), "json: {text}");
        let loaded = load_from_dir(temp.path());
        assert_eq!(loaded, selection);
        assert_eq!(loaded.count(Species::Ace), 3);
    }

    #[test]
    fn spiderman_key_round_trips_and_old_config_without_spiderman_keeps_loading() {
        let temp = TempDir::new("spidermanconfig");
        fs::write(
            temp.path().join(CONFIG_FILE_NAME),
            r#"{"cat":2,"dog":1,"ace":1}"#,
        )
        .unwrap();
        let old = load_from_dir(temp.path());
        assert_eq!(old.count(Species::Cat), 2);
        assert_eq!(old.count(Species::Dog), 1);
        assert_eq!(old.count(Species::Ace), 1);
        assert_eq!(
            old.count(Species::Spiderman),
            0,
            "old config without spiderman loads Spiderman as 0"
        );

        let mut selection = Selection::default();
        assert!(selection.remove(Species::Cat));
        assert!(selection.add(Species::Spiderman));
        assert!(selection.add(Species::Spiderman));
        assert!(selection.add(Species::Spiderman));
        save_to_dir(temp.path(), &selection).unwrap();
        let text = fs::read_to_string(temp.path().join(CONFIG_FILE_NAME)).unwrap();
        assert!(text.contains("\"spiderman\": 3"), "json: {text}");
        let loaded = load_from_dir(temp.path());
        assert_eq!(loaded, selection);
        assert_eq!(loaded.count(Species::Spiderman), 3);
    }
    #[test]
    fn arbolito_and_asta_keys_round_trip_and_old_configs_keep_loading() {
        let temp = TempDir::new("arbolitoconfig");
        fs::write(
            temp.path().join(CONFIG_FILE_NAME),
            r#"{"cat":2,"dog":1,"spiderman":1,"pato":1}"#,
        )
        .unwrap();
        let old = load_from_dir(temp.path());
        assert_eq!(old.count(Species::Cat), 2);
        assert_eq!(old.count(Species::Dog), 1);
        assert_eq!(old.count(Species::Spiderman), 1);
        assert_eq!(old.count(Species::Duck), 1);
        assert_eq!(
            old.count(Species::Arbolito),
            0,
            "old config without arbolito loads Arbolito as 0"
        );
        assert_eq!(old.count(Species::Asta), 0, "old config defaults Asta to 0");

        let mut selection = Selection::default();
        assert!(selection.remove(Species::Cat));
        for _ in 0..3 {
            assert!(selection.add(Species::Arbolito));
        }
        for _ in 0..2 {
            assert!(selection.add(Species::Asta));
        }
        save_to_dir(temp.path(), &selection).unwrap();
        let text = fs::read_to_string(temp.path().join(CONFIG_FILE_NAME)).unwrap();
        assert!(text.contains("\"arbolito\": 3"), "json: {text}");
        assert!(text.contains("\"asta\": 2"), "json: {text}");
        let loaded = load_from_dir(temp.path());
        assert_eq!(loaded, selection);
        assert_eq!(loaded.count(Species::Arbolito), 3);
        assert_eq!(loaded.count(Species::Asta), 2);

        for alias in ["arbol", "tree"] {
            fs::write(
                temp.path().join(CONFIG_FILE_NAME),
                format!(r#"{{"{alias}":2}}"#),
            )
            .unwrap();
            let aliased = load_from_dir(temp.path());
            assert_eq!(
                aliased.count(Species::Arbolito),
                2,
                "config alias {alias} must load Arbolito"
            );
        }
    }

    #[test]
    fn old_config_without_arbolito_positions_keeps_loading() {
        let temp = TempDir::new("oldarbolito");
        fs::write(
            temp.path().join(CONFIG_FILE_NAME),
            r#"{"cat":2,"dog":1,"arbolito":3,"pato":1,"duck_positions":[{"x":10,"y":20}]}"#,
        )
        .unwrap();
        let loaded = load_from_dir(temp.path());
        assert_eq!(loaded.count(Species::Arbolito), 3);
        assert_eq!(loaded.count(Species::Duck), 1);
        assert_eq!(
            loaded.duck_positions,
            vec![DuckPosition { x: 10, y: 20 }]
        );
        assert!(loaded.arbolito_positions.is_empty());
        assert_eq!(loaded.total(), 7);
    }

    #[test]
    fn arbolito_positions_round_trip_through_json_with_duck_positions() {
        let temp = TempDir::new("arbolitopositions");
        let mut selection =
            Selection::from_species([Species::Arbolito, Species::Arbolito, Species::Duck]);
        selection.arbolito_positions = vec![
            DuckPosition { x: 150, y: 912 },
            DuckPosition { x: -900, y: 896 },
        ];
        selection.duck_positions = vec![DuckPosition { x: 120, y: 340 }];
        save_to_dir(temp.path(), &selection).unwrap();
        let text = fs::read_to_string(temp.path().join(CONFIG_FILE_NAME)).unwrap();
        assert!(text.contains("\"arbolito\": 2"), "json: {text}");
        assert!(text.contains("\"arbolito_positions\""), "json: {text}");
        assert!(text.contains("\"duck_positions\""), "json: {text}");
        let loaded = load_from_dir(temp.path());
        assert_eq!(loaded, selection);
        assert_eq!(loaded.count(Species::Arbolito), 2);
        assert_eq!(loaded.duck_positions, selection.duck_positions);
        assert_eq!(loaded.arbolito_positions, selection.arbolito_positions);

        let empty = Selection::from_species([Species::Cat]);
        save_to_dir(temp.path(), &empty).unwrap();
        let text = fs::read_to_string(temp.path().join(CONFIG_FILE_NAME)).unwrap();
        assert!(
            !text.contains("arbolito_positions"),
            "empty arbolito positions must not be serialized: {text}"
        );
    }

}
