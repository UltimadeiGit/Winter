//! Values that can be changed in a file while the game runs.

use std::{
    fs,
    ops::Deref,
    path::PathBuf,
    time::{Duration, Instant, SystemTime},
};

use serde::de::DeserializeOwned;

use crate::Error;

const CHECK_EVERY: Duration = Duration::from_millis(250);

/// Values read from a TOML file and re-read whenever it is saved.
pub struct Live<T> {
    path: PathBuf,
    value: T,
    modified: Option<SystemTime>,
    checked: Instant,
}

impl<T: DeserializeOwned> Live<T> {
    pub fn load(path: impl Into<PathBuf>) -> Result<Self, Error> {
        let path = path.into();
        let modified = fs::metadata(&path).and_then(|m| m.modified()).ok();
        let value = read(&path)?;
        Ok(Self {
            path,
            value,
            modified,
            checked: Instant::now(),
        })
    }

    /// Picks up any change to the file. A mistake in it is reported and the
    /// last good values stay in use.
    pub fn refresh(&mut self) {
        if self.checked.elapsed() < CHECK_EVERY {
            return;
        }
        self.checked = Instant::now();
        let modified = fs::metadata(&self.path).and_then(|m| m.modified()).ok();
        // Some editors briefly remove the file while saving.
        if modified.is_none() || modified == self.modified {
            return;
        }
        self.modified = modified;
        match read(&self.path) {
            Ok(value) => {
                self.value = value;
                println!("reloaded {}", self.path.display());
            }
            Err(e) => eprintln!("{e}"),
        }
    }
}

impl<T> Deref for Live<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.value
    }
}

fn read<T: DeserializeOwned>(path: &PathBuf) -> Result<T, Error> {
    let text =
        fs::read_to_string(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()).into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Values {
        speed: f32,
    }

    #[test]
    fn follows_the_file_and_survives_mistakes() {
        let path = std::env::temp_dir().join(format!("winter-live-{}.toml", std::process::id()));
        let mut saved = SystemTime::now();
        let mut save = |text: &str| {
            saved += Duration::from_secs(5);
            fs::write(&path, text).unwrap();
            fs::File::options()
                .write(true)
                .open(&path)
                .unwrap()
                .set_modified(saved)
                .unwrap();
        };
        save("speed = 1.0");
        let mut live = Live::<Values>::load(&path).unwrap();
        let refresh = |live: &mut Live<Values>| {
            live.checked -= CHECK_EVERY;
            live.refresh();
        };
        save("speed = 2.0");
        refresh(&mut live);
        assert_eq!(live.speed, 2.0);
        save("sped = 3.0");
        refresh(&mut live);
        assert_eq!(live.speed, 2.0);
        save("speed = 4.0");
        refresh(&mut live);
        assert_eq!(live.speed, 4.0);
        fs::remove_file(&path).unwrap();
        assert!(Live::<Values>::load(&path).is_err());
    }
}
