//! The graphics settings of a game: what its own engine.ini says, and what was changed here. The
//! file of the game is only read; what is changed here is kept with the settings of this program.
//!
//! What a level does is in the readers of the rules, which ask `anno_files::quality::level`:
//! ViewDistance when people get simpler meshes and when small parts are left out, Shadow how the
//! map of the sun's shadow is cut, FeedbackQualityLevel how many people are out.
use std::path::PathBuf;
use std::ptr::null_mut;

use anno_files::game::{Game, Which};
use anno_files::json::Json;
use anno_files::options_menu::key_of;
use anno_files::quality::{Choice, Quality, STREET_LIFE, takes};

use crate::kept::Kept;
use crate::system::SHGetFolderPathW;
use crate::window::say;

const DOCUMENTS: i32 = 5; // CSIDL_PERSONAL
const LONGEST: usize = 260; // MAX_PATH
const PRESET: &str = "GraphicsQuality";

/// Where the user has the documents, which can be in OneDrive.
pub(crate) fn documents() -> Option<PathBuf> {
    let mut path = [0_u16; LONGEST];
    // SAFETY: the path has room for LONGEST letters, which is what Windows writes at the most.
    let told = unsafe { SHGetFolderPathW(null_mut(), DOCUMENTS, null_mut(), 0, path.as_mut_ptr()) };
    let end = path.iter().position(|&own| own == 0)?;
    (told == 0 && end > 0).then(|| PathBuf::from(String::from_utf16_lossy(&path[..end])))
}

pub struct Graphics {
    pub which: Which,
    quality: Quality,
    /// All that the game keeps, for the options that have no level in a preset.
    saved: Option<Json>,
    /// What the player has in the game, or what a new game has. None: NOT FOUND.
    games: Option<Choice>,
    now: Option<Choice>,
}

impl Graphics {
    pub fn read(game: &Game) -> Self {
        let quality = Quality::read(game);
        let saved = documents().and_then(|own| quality.saved(&own));
        // A game that was never started has the preset of a new one.
        let games = quality.choice(
            saved
                .as_ref()
                .unwrap_or(&Json::Object(vec![("RenderEngine".into(), Json::Object(Vec::new()))])),
        );
        let mut own = Self { which: game.which, now: games.clone(), games, saved, quality };
        for what in &own.quality.not_found {
            say(&format!("NOT FOUND in the graphics settings: {what}"));
        }
        let kept = Kept::read().get(own.name()).map(String::from);
        if let Some(kept) = kept.filter(|own| !own.is_empty()) {
            own.takes(&kept);
        }
        own.counts();
        own
    }

    /// All that the game keeps in its engine.ini.
    pub fn saved(&self) -> Option<&Json> {
        self.saved.as_ref()
    }

    /// Under which name they are kept.
    pub fn name(&self) -> &'static str {
        match self.which {
            Which::Anno1800 => "graphics-1800",
            Which::Anno117 => "graphics-117",
        }
    }

    /// Let the levels do what they do here.
    fn counts(&self) {
        let Some(now) = &self.now else { return };
        let levels = now.levels.all.iter().map(|&own| own.into());
        let levels = levels.chain([now.levels.street_life as usize]);
        let all = self.keys().map(String::from).zip(levels).collect();
        takes(self.which, all);
        say(&format!("Selected graphics levels before viewer overrides: {}", self.told(now)));
    }

    fn place(&self, option: &str) -> Option<usize> {
        let key = key_of(option, self.keys())?;
        self.keys().position(|own| own == key)
    }

    fn keys(&self) -> impl Iterator<Item = &str> {
        self.quality.settings.iter().map(|own| own.name.as_str()).chain([STREET_LIFE])
    }

    /// The level of that *option* in the levels of a preset.
    fn level(&self, option: &str) -> Option<usize> {
        let (levels, place) = (&self.now.as_ref()?.levels, self.place(option)?);
        Some(levels.all.get(place).map_or(levels.street_life as usize, |&own| own.into()))
    }

    /// The number that an *option* of the menus has. None: the game keeps none that is known here.
    pub fn number(&self, option: &str) -> Option<f64> {
        if option == PRESET {
            return Some(self.now.as_ref()?.preset as f64);
        }
        if let Some(own) = self.level(option) {
            return Some(own as f64);
        }
        let mut all = Vec::new();
        for part in ["RenderEngine", "Window"] {
            self.leaves(self.saved.as_ref()?.get(part), &mut all);
        }
        let key = key_of(option, all.iter().map(|own| own.0))?;
        all.iter().find(|own| own.0 == key).map(|own| own.1)
    }

    /// The numbers and switches in *node*, without the levels of the presets.
    fn leaves<'a>(&self, node: Option<&'a Json>, found: &mut Vec<(&'a str, f64)>) {
        let Some(Json::Object(all)) = node else { return };
        for (name, own) in all {
            match own {
                Json::Number(own) => found.push((name, *own)),
                Json::Is(own) => found.push((name, f64::from(u8::from(*own)))),
                Json::Object(_) if self.quality.presets.iter().any(|own| own.name == *name) => {}
                Json::Object(_) => self.leaves(Some(own), found),
                _ => {}
            }
        }
    }

    /// The levels are those of the game.
    pub fn is_as_in_game(&self) -> bool {
        self.now == self.games
    }

    pub fn resets(&mut self) {
        self.now.clone_from(&self.games);
        self.counts();
    }

    /// Choose *number* for the *option*: a preset sets all levels, and a level of its own makes it
    /// the player's preset, the last one.
    pub fn sets(&mut self, option: &str, number: usize) {
        let place = self.place(option);
        let Some(now) = &mut self.now else { return };
        let last = self.quality.presets.len().saturating_sub(1);
        if option == PRESET {
            let Some(preset) = self.quality.presets.get(number) else { return };
            now.preset = number;
            if number != last {
                now.levels = preset.levels.clone(); // the last one keeps what is there
            }
        } else if let Some(place) = place {
            match now.levels.all.get_mut(place) {
                Some(own) => *own = (number as u8).min(self.quality.settings[place].largest),
                None => now.levels.street_life = number as u32,
            }
            now.preset = last;
        }
        self.counts();
    }

    /// What is kept of them; "" when they are those of the game.
    pub fn written(&self) -> String {
        let Some(now) = self.now.as_ref().filter(|_| !self.is_as_in_game()) else {
            return String::new();
        };
        self.told(now)
    }

    fn told(&self, now: &Choice) -> String {
        let levels = now.levels.all.iter().map(|&own| u32::from(own));
        let levels = self.keys().zip(levels.chain([now.levels.street_life]));
        let levels = levels.map(|(name, level)| format!(";{name}:{level}"));
        self.quality.presets[now.preset].name.clone() + &levels.collect::<String>()
    }

    /// The other way round.
    fn takes(&mut self, written: &str) {
        let mut parts = written.split(';');
        let name = parts.next().unwrap_or_default();
        let preset = self.quality.presets.iter().position(|own| own.name == name);
        let (Some(preset), Some(mut now)) = (preset, self.now.clone()) else { return };
        now.preset = preset;
        for (name, level) in parts.filter_map(|own| own.split_once(':')) {
            let place = self.quality.settings.iter().position(|own| own.name == name);
            match (place, level.parse::<u32>()) {
                (Some(place), Ok(level)) => {
                    let most = self.quality.settings[place].largest;
                    now.levels.all[place] = level.min(most.into()) as u8;
                }
                (None, Ok(level)) if name == STREET_LIFE => now.levels.street_life = level,
                _ => {}
            }
        }
        self.now = Some(now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anno_files::quality::{Levels, Preset, Setting};

    fn some() -> Graphics {
        let setting = |name: &str, largest| Setting { name: name.into(), largest, is_own: true };
        let preset = |name: &str, level| Preset {
            name: name.into(),
            levels: Levels { all: vec![level; 2], street_life: level.into() },
        };
        let text = r#"{"RenderEngine": {"QualitySetting": "Low", "Upscaling": {"DLSS": 3},
            "Custom": {"Texture": 9}}, "Window": {"VSync": 1, "EnableHDR": false}}"#;
        let saved = Json::read(text);
        let quality = Quality {
            which: Which::Anno117,
            settings: vec![setting("Water", 3), setting("ViewDistance", 4)],
            presets: vec![preset("Low", 0), preset("High", 2), preset("Custom", 1)],
            usual: Some(0),
            reach: None,
            far_reach: None,
            file: None,
            not_found: Vec::new(),
        };
        let games = quality.choice(saved.as_ref().unwrap());
        Graphics { which: Which::Anno117, quality, saved, now: games.clone(), games }
    }

    #[test]
    fn a_preset_and_a_level_of_its_own() {
        let mut own = some();
        assert_eq!((own.number("GraphicsQuality"), own.number("Water")), (Some(0.0), Some(0.0)));
        assert_eq!(own.written(), "");
        own.sets("GraphicsQuality", 1);
        assert_eq!((own.number("Water"), own.number("Feedback")), (Some(2.0), Some(2.0)));
        own.sets("Water", 7);
        assert_eq!((own.number("GraphicsQuality"), own.number("Water")), (Some(2.0), Some(3.0)));
        assert_eq!(own.written(), "Custom;Water:3;ViewDistance:2;FeedbackQualityLevel:2");
        let (written, mut other) = (own.written(), some());
        other.takes(&written);
        assert_eq!(other.now, own.now);
        other.takes("Nonsense;Water:1");
        assert_eq!(other.now, own.now);
        own.resets();
        assert!(own.is_as_in_game());
    }

    #[test]
    fn what_stands_beside_the_presets() {
        let own = some();
        let numbers = ["DLSS", "VSync", "EnableHDR", "Texture"].map(|name| own.number(name));
        assert_eq!(numbers, [Some(3.0), Some(1.0), Some(0.0), None]);
    }
}
