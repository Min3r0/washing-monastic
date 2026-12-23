//! La sauvegarde : les deniers, l'arme, les prières, les pénitences, la
//! carrière, les stats et les améliorations du moine sont gardés dans un petit
//! fichier quand on ferme le jeu.
//!
//! - ce fichier lit la sauvegarde au lancement et l'écrit quand il le faut ;
//! - `file` : où est le fichier, comment le lire et l'écrire sans l'abîmer.
//!
//! La run en cours n'est pas gardée : au lancement suivant, le moine est au
//! monastère, avec les deniers qu'il avait ramassés.

use std::path::PathBuf;

use bevy::prelude::*;
use bevy::window::ExitSystems;
use serde::{Deserialize, Deserializer, Serialize};

use crate::coins::Purse;
use crate::combat::{EquippedWeapon, WeaponUpgrades};
use crate::penances::Penances;
use crate::prayers::EquippedPrayers;
use crate::ranks::{Career, MonkStats};
use crate::run::RunState;

mod file;

use file::SaveFile;

/// Reprend la partie là où elle en était, et la garde au fil du jeu.
#[derive(Debug, Default)]
pub struct SavePlugin {
    /// Le fichier de sauvegarde. `None` : à sa place habituelle, dans le
    /// dossier de données de l'utilisateur.
    pub path: Option<PathBuf>,
}

impl Plugin for SavePlugin {
    fn build(&self, app: &mut App) {
        let Some(path) = self.path.clone().or_else(file::default_path) else {
            warn!("Aucun dossier où sauvegarder : la partie ne sera pas gardée");
            return;
        };
        let mut file = SaveFile::new(path);
        // Dès maintenant : le moine apparaît avec son arme à la première image.
        let game = file.read();
        app.insert_resource(Purse::new(game.coins))
            .insert_resource(game.weapon)
            .insert_resource(game.prayers)
            .insert_resource(game.penances)
            .insert_resource(game.career)
            .insert_resource(game.stats)
            .insert_resource(game.upgrades.clone())
            .insert_resource(Saved { file, game })
            // Après que Bevy a décidé de fermer le jeu : c'est la dernière
            // image, donc la dernière occasion de sauvegarder.
            .add_systems(Last, save_progress.after(ExitSystems));
    }
}

/// Ce qui est gardé. Une valeur absente ou inconnue (une arme d'une autre
/// version du jeu…) prend sa valeur de départ sans faire perdre les autres.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
struct SavedGame {
    #[serde(rename = "deniers", deserialize_with = "or_default")]
    coins: u32,
    #[serde(rename = "arme", deserialize_with = "or_default")]
    weapon: EquippedWeapon,
    #[serde(rename = "prieres", deserialize_with = "or_default")]
    prayers: EquippedPrayers,
    #[serde(rename = "penitences", deserialize_with = "or_default")]
    penances: Penances,
    #[serde(rename = "carriere", deserialize_with = "or_default")]
    career: Career,
    #[serde(rename = "stats", deserialize_with = "or_default")]
    stats: MonkStats,
    #[serde(rename = "ameliorations", deserialize_with = "or_default")]
    upgrades: WeaponUpgrades,
}

/// Lit une valeur, ou prend celle de départ si elle est incompréhensible.
fn or_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Default + serde::de::DeserializeOwned,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(serde_json::from_value(value).unwrap_or_else(|error| {
        warn!("Valeur ignorée dans la sauvegarde : {error}");
        T::default()
    }))
}

/// La sauvegarde telle qu'elle est sur le disque.
#[derive(Resource, Debug)]
struct Saved {
    file: SaveFile,
    game: SavedGame,
}

/// Écrit la sauvegarde si quelque chose a changé.
///
/// Pendant une run, on attend la fin de la run ou la fermeture du jeu :
/// écrire à chaque denier ramassé pourrait faire saccader le combat.
fn save_progress(
    run_state: Res<State<RunState>>,
    exits: MessageReader<AppExit>,
    purse: Res<Purse>,
    weapon: Res<EquippedWeapon>,
    prayers: Res<EquippedPrayers>,
    penances: Res<Penances>,
    career: Res<Career>,
    stats: Res<MonkStats>,
    upgrades: Res<WeaponUpgrades>,
    mut saved: ResMut<Saved>,
) {
    if *run_state.get() == RunState::Playing && exits.is_empty() {
        return;
    }
    let game = SavedGame {
        coins: purse.coins(),
        weapon: *weapon,
        prayers: *prayers,
        penances: *penances,
        career: *career,
        stats: *stats,
        upgrades: upgrades.clone(),
    };
    if game != saved.game {
        saved.file.write(&game);
        // Même en cas d'échec : on ne réessaie pas à chaque image.
        saved.game = game;
    }
}

#[cfg(test)]
mod tests;
