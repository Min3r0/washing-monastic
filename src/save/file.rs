//! Le fichier de sauvegarde : son emplacement, sa lecture et son écriture.

use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};

use bevy::prelude::*;

use super::SavedGame;

const FOLDER: &str = "Washing Monastic";
const FILE_NAME: &str = "sauvegarde.json";
/// La nouvelle sauvegarde, le temps de l'écrire.
const DRAFT_EXTENSION: &str = "nouveau";
/// Une sauvegarde illisible est mise de côté sous ce nom.
const UNREADABLE_EXTENSION: &str = "illisible";

/// La place habituelle de la sauvegarde, selon le système :
/// `%APPDATA%` sous Windows, `~/Library/Application Support` sous macOS,
/// `~/.local/share` sous Linux.
pub(super) fn default_path() -> Option<PathBuf> {
    let folder = |name: &str| {
        std::env::var_os(name)
            .filter(|value: &OsString| !value.is_empty())
            .map(PathBuf::from)
    };
    let data = if cfg!(windows) {
        folder("APPDATA")
    } else if cfg!(target_os = "macos") {
        folder("HOME").map(|home| home.join("Library/Application Support"))
    } else {
        folder("XDG_DATA_HOME").or_else(|| folder("HOME").map(|home| home.join(".local/share")))
    };
    data.map(|data| data.join(FOLDER).join(FILE_NAME))
}

/// Le fichier de sauvegarde.
#[derive(Debug)]
pub(super) struct SaveFile {
    path: PathBuf,
    /// Faux si le fichier contient une partie qu'on n'a pas pu lire ni mettre
    /// de côté : on n'écrit pas par-dessus.
    writable: bool,
}

impl SaveFile {
    pub(super) fn new(path: PathBuf) -> Self {
        Self {
            path,
            writable: true,
        }
    }

    /// La partie gardée, ou une nouvelle partie s'il n'y en a pas.
    pub(super) fn read(&mut self) -> SavedGame {
        let error = match read_game(&self.path) {
            Ok(game) => {
                info!("Partie reprise : {}", self.path.display());
                return game;
            }
            Err(error) if error.kind() == ErrorKind::NotFound => return SavedGame::default(),
            Err(error) => error,
        };
        let aside = self.path.with_extension(UNREADABLE_EXTENSION);
        warn!(
            "Sauvegarde illisible ({error}), mise de côté : {}",
            aside.display()
        );
        if let Err(error) = fs::rename(&self.path, &aside) {
            error!("Impossible de la mettre de côté, la partie ne sera pas gardée : {error}");
            self.writable = false;
        }
        SavedGame::default()
    }

    /// Garde `game`. Un échec est signalé, mais n'arrête pas le jeu.
    pub(super) fn write(&self, game: &SavedGame) {
        if !self.writable {
            return;
        }
        if let Err(error) = write_game(&self.path, game) {
            error!("Impossible de sauvegarder : {error}");
        }
    }
}

fn read_game(path: &Path) -> io::Result<SavedGame> {
    Ok(serde_json::from_str(&fs::read_to_string(path)?)?)
}

/// Écrit d'abord à côté, puis remplace l'ancienne sauvegarde d'un seul coup :
/// si le jeu s'arrête au milieu, l'ancienne est intacte.
fn write_game(path: &Path, game: &SavedGame) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let draft = path.with_extension(DRAFT_EXTENSION);
    let mut file = File::create(&draft)?;
    file.write_all(&serde_json::to_vec_pretty(game)?)?;
    file.sync_all()?;
    drop(file);
    fs::rename(draft, path)
}
