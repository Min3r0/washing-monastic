//! Les améliorations des armes (logique pure) : chaque arme a un petit arbre
//! de deux branches, et chaque branche se monte niveau par niveau.
//!
//! Elles s'achètent au monastère et sont gardées pour toujours. Ce que vaut
//! chaque niveau est écrit à côté de l'arme, dans un tableau [`Levels`].
//!
//! Pour ajouter une branche : une variante de [`Upgrade`], sa place dans
//! [`Upgrade::ALL`] et [`Upgrade::of`], ses textes, puis son tableau dans
//! l'arme.

use std::collections::BTreeMap;

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::EquippedWeapon;
use super::aspergillum::{SPLASH_DAMAGE, WASHED_DAMAGE_FACTOR};
use super::censer::{CENSER_DAMAGE, CLOUD_LIFETIME};
use super::crosier::{CROSIER_DAMAGE, STUN_SECONDS};
use super::ferula::{FERULA_DAMAGE, PIXELS_PER_STEP, WAVE_RANGE};
use super::hosts::{FAN_EVERY, PIERCED_ENEMIES};
use super::monstrance::{BEAM_PACE, BLAZING_AFTER, KINDLING};
use super::paten::{PATEN_DAMAGE, RICOCHETS};

/// Nombre de branches dans l'arbre d'une arme.
pub const BRANCHES: usize = 2;
/// Nombre de niveaux dans une branche.
pub const MAX_LEVEL: u8 = 3;
/// Prix de chaque niveau d'une branche, en deniers.
const PRICES: [u32; MAX_LEVEL as usize] = [15, 30, 60];

/// Ce que vaut un réglage d'arme sans amélioration, puis à chaque niveau.
pub(super) type Levels<T> = [T; MAX_LEVEL as usize + 1];

/// Une branche de l'arbre d'une arme.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Upgrade {
    /// Hosties : certains lancers en envoient trois, en éventail.
    HostFan,
    /// Hosties : elles traversent des ennemis.
    HostPierce,
    /// Encensoir : ses coups font plus mal.
    CenserWeight,
    /// Encensoir : ses nuages durent plus longtemps.
    CenserIncense,
    /// Patène : elle ricoche plus de fois avant de revenir.
    PatenRicochets,
    /// Patène : elle fait plus mal à chaque passage.
    PatenEdge,
    /// Ostensoir : le rayon devient fort plus vite.
    BeamKindling,
    /// Ostensoir : il ralentit moins le moine.
    BeamEase,
    /// Goupillon : ses coups font plus mal.
    AspergillumStrength,
    /// Goupillon : les ennemis lavés sont plus fragiles.
    AspergillumWash,
    /// Crosse : ses coups font plus mal.
    CrosierWeight,
    /// Crosse : elle étourdit plus longtemps.
    CrosierStun,
    /// Férule : ses ondes font plus mal.
    FerulaMight,
    /// Férule : son onde en ligne va plus loin.
    FerulaWave,
}

impl Upgrade {
    /// Toutes les branches de toutes les armes.
    pub const ALL: [Self; EquippedWeapon::ALL.len() * BRANCHES] = [
        Self::HostFan,
        Self::HostPierce,
        Self::CenserWeight,
        Self::CenserIncense,
        Self::PatenRicochets,
        Self::PatenEdge,
        Self::BeamKindling,
        Self::BeamEase,
        Self::AspergillumStrength,
        Self::AspergillumWash,
        Self::CrosierWeight,
        Self::CrosierStun,
        Self::FerulaMight,
        Self::FerulaWave,
    ];

    /// Les branches de l'arbre de `weapon`.
    #[must_use]
    pub fn of(weapon: EquippedWeapon) -> [Self; BRANCHES] {
        match weapon {
            EquippedWeapon::Hosts => [Self::HostFan, Self::HostPierce],
            EquippedWeapon::Censer => [Self::CenserWeight, Self::CenserIncense],
            EquippedWeapon::Paten => [Self::PatenRicochets, Self::PatenEdge],
            EquippedWeapon::Monstrance => [Self::BeamKindling, Self::BeamEase],
            EquippedWeapon::Aspergillum => [Self::AspergillumStrength, Self::AspergillumWash],
            EquippedWeapon::Crosier => [Self::CrosierWeight, Self::CrosierStun],
            EquippedWeapon::Ferula => [Self::FerulaMight, Self::FerulaWave],
        }
    }

    /// Nom affiché à l'écran, sans accent : la police par défaut de Bevy ne
    /// les a pas.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::HostFan => "Volee",
            Self::HostPierce => "Percee",
            Self::CenserWeight => "Encensoir lourd",
            Self::CenserIncense => "Encens tenace",
            Self::PatenRicochets => "Rebonds",
            Self::PatenEdge => "Bord tranchant",
            Self::BeamKindling => "Embrasement",
            Self::BeamEase => "Bras solides",
            Self::AspergillumStrength => "Jet puissant",
            Self::AspergillumWash => "Grand lavage",
            Self::CrosierWeight => "Crosse lourde",
            Self::CrosierStun => "Coup sonnant",
            Self::FerulaMight => "Main lourde",
            Self::FerulaWave => "Onde longue",
        }
    }

    /// Ce que fait la branche au niveau `level`, en une ligne, sans accent
    /// non plus.
    #[must_use]
    pub fn effect(self, level: u8) -> String {
        let level = usize::from(level.min(MAX_LEVEL));
        match self {
            Self::HostFan => match FAN_EVERY[level] {
                None => "une hostie par lancer".into(),
                Some(throws) => format!("eventail 1 fois sur {throws}"),
            },
            Self::HostPierce => match PIERCED_ENEMIES[level] {
                0 => "s'arrete au 1er ennemi".into(),
                1 => "traverse 1 ennemi".into(),
                enemies => format!("traverse {enemies} ennemis"),
            },
            Self::CenserWeight => format!("{} degats par coup", decimal(CENSER_DAMAGE[level])),
            Self::CenserIncense => format!("nuages de {} s", decimal(CLOUD_LIFETIME[level])),
            Self::PatenRicochets => format!("{} ricochets", RICOCHETS[level]),
            Self::PatenEdge => format!("{} degats / passage", decimal(PATEN_DAMAGE[level])),
            Self::BeamKindling => {
                let seconds = BLAZING_AFTER / KINDLING[level];
                format!("plein feu en {} s", decimal(seconds))
            }
            Self::BeamEase => format!("vitesse : {} %", percent(BEAM_PACE[level])),
            Self::AspergillumStrength => {
                format!("{} degats par coup", decimal(SPLASH_DAMAGE[level]))
            }
            Self::AspergillumWash => {
                let bonus = percent(WASHED_DAMAGE_FACTOR[level] - 1.0);
                format!("+{bonus} % sur les laves")
            }
            Self::CrosierWeight => format!("{} degats par coup", decimal(CROSIER_DAMAGE[level])),
            Self::CrosierStun => format!("etourdit {} s", decimal(STUN_SECONDS[level])),
            Self::FerulaMight => format!("{} degats par coup", decimal(FERULA_DAMAGE[level])),
            Self::FerulaWave => format!(
                "onde de {} pas",
                decimal(WAVE_RANGE[level] / PIXELS_PER_STEP)
            ),
        }
    }

    /// Son nom dans le fichier de sauvegarde : le changer ferait perdre cette
    /// amélioration aux joueurs.
    fn saved_name(self) -> &'static str {
        match self {
            Self::HostFan => "hosties-volee",
            Self::HostPierce => "hosties-percee",
            Self::CenserWeight => "encensoir-lourd",
            Self::CenserIncense => "encensoir-tenace",
            Self::PatenRicochets => "patene-rebonds",
            Self::PatenEdge => "patene-tranchant",
            Self::BeamKindling => "ostensoir-embrasement",
            Self::BeamEase => "ostensoir-bras",
            Self::AspergillumStrength => "goupillon-jet",
            Self::AspergillumWash => "goupillon-lavage",
            Self::CrosierWeight => "crosse-lourde",
            Self::CrosierStun => "crosse-etourdissement",
            Self::FerulaMight => "ferule-lourde",
            Self::FerulaWave => "ferule-onde",
        }
    }
}

/// Écrit `value` à la française, avec deux décimales au plus.
fn decimal(value: f32) -> String {
    let rounded = (value * 100.0).round() / 100.0;
    rounded.to_string().replace('.', ",")
}

fn percent(share: f32) -> f32 {
    (share * 100.0).round()
}

/// Le niveau de chaque branche. Il est gardé d'une run à l'autre.
#[derive(Resource, Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "BTreeMap<String, u8>", into = "BTreeMap<String, u8>")]
pub struct WeaponUpgrades {
    /// Une branche absente est au niveau 0. Aucune ne dépasse [`MAX_LEVEL`].
    levels: BTreeMap<Upgrade, u8>,
}

impl WeaponUpgrades {
    /// Le niveau de `upgrade`, de 0 à [`MAX_LEVEL`].
    #[must_use]
    pub fn level(&self, upgrade: Upgrade) -> u8 {
        self.levels.get(&upgrade).copied().unwrap_or(0)
    }

    /// Le prix du prochain niveau, en deniers, ou `None` s'il n'y en a plus.
    #[must_use]
    pub fn next_price(&self, upgrade: Upgrade) -> Option<u32> {
        PRICES.get(usize::from(self.level(upgrade))).copied()
    }

    /// Monte `upgrade` d'un niveau, sauf si elle est déjà au plus haut.
    pub fn raise(&mut self, upgrade: Upgrade) {
        self.set(upgrade, self.level(upgrade).saturating_add(1));
    }

    fn set(&mut self, upgrade: Upgrade, level: u8) {
        self.levels.insert(upgrade, level.min(MAX_LEVEL));
    }

    /// La valeur du tableau `levels` au niveau de `upgrade`.
    pub(super) fn pick<T: Copy>(&self, upgrade: Upgrade, levels: &Levels<T>) -> T {
        levels[usize::from(self.level(upgrade))]
    }
}

impl From<BTreeMap<String, u8>> for WeaponUpgrades {
    /// Un nom inconnu (une branche d'une autre version du jeu) est ignoré.
    fn from(saved: BTreeMap<String, u8>) -> Self {
        let mut upgrades = Self::default();
        for upgrade in Upgrade::ALL {
            if let Some(level) = saved.get(upgrade.saved_name()) {
                upgrades.set(upgrade, *level);
            }
        }
        upgrades
    }
}

impl From<WeaponUpgrades> for BTreeMap<String, u8> {
    fn from(upgrades: WeaponUpgrades) -> Self {
        upgrades
            .levels
            .into_iter()
            .map(|(upgrade, level)| (upgrade.saved_name().to_owned(), level))
            .collect()
    }
}

/// Des améliorations avec `upgrade` au niveau `level`, pour les tests.
#[cfg(test)]
pub(crate) fn upgraded(upgrade: Upgrade, level: u8) -> WeaponUpgrades {
    let mut upgrades = WeaponUpgrades::default();
    upgrades.set(upgrade, level);
    upgrades
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_branch_belongs_to_one_weapon() {
        let branches: Vec<Upgrade> = EquippedWeapon::ALL
            .into_iter()
            .flat_map(Upgrade::of)
            .collect();
        assert_eq!(branches, Upgrade::ALL);
    }

    #[test]
    fn levels_cost_more_and_more_then_stop() {
        let mut upgrades = WeaponUpgrades::default();
        let mut last_price = 0;
        for level in 0..MAX_LEVEL {
            assert_eq!(upgrades.level(Upgrade::HostFan), level);
            let price = upgrades.next_price(Upgrade::HostFan).expect("il en reste");
            assert!(price > last_price);
            last_price = price;
            upgrades.raise(Upgrade::HostFan);
        }
        assert_eq!(upgrades.next_price(Upgrade::HostFan), None);
        upgrades.raise(Upgrade::HostFan);
        assert_eq!(upgrades.level(Upgrade::HostFan), MAX_LEVEL);
        assert_eq!(upgrades.level(Upgrade::HostPierce), 0);
    }

    #[test]
    fn every_level_changes_something() {
        for upgrade in Upgrade::ALL {
            for level in 0..MAX_LEVEL {
                assert_ne!(upgrade.effect(level), upgrade.effect(level + 1));
            }
        }
    }

    #[test]
    fn numbers_are_written_the_french_way() {
        assert_eq!(decimal(2.5), "2,5");
        assert_eq!(decimal(2.0), "2");
        assert_eq!(decimal(2.0 / 1.6), "1,25");
        assert_eq!(Upgrade::AspergillumWash.effect(0), "+50 % sur les laves");
    }

    #[test]
    fn a_save_from_another_version_is_understood() {
        let saved = r#"{"hosties-volee": 2, "fiole-magique": 1, "patene-rebonds": 200}"#;
        let upgrades: WeaponUpgrades = serde_json::from_str(saved).expect("lisible");
        assert_eq!(upgrades.level(Upgrade::HostFan), 2);
        assert_eq!(upgrades.level(Upgrade::PatenRicochets), MAX_LEVEL);
        assert_eq!(upgrades.level(Upgrade::HostPierce), 0);
    }
}
