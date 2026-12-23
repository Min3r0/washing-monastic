//! Les pénitences : ce qui rend une run plus dure, et plus riche en deniers,
//! choisi au monastère.
//!
//! Chaque pénitence a quelques cierges. Le joueur en allume autant qu'il
//! veut avant de partir, et chaque cierge allumé ajoute 1 au niveau de
//! difficulté de la run.
//!
//! Ce module dit seulement combien chaque pénitence change les choses. Ceux
//! qui s'en servent lisent [`Penances`] : les ennemis pour leur vitesse et
//! leur vie, le donjon pour leur nombre, le moine pour les coups et les soins,
//! les deniers pour la récompense.

use std::collections::BTreeMap;

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// Part de vitesse que chaque cierge de célérité donne aux ennemis.
const HASTE_PER_CANDLE: f32 = 0.2;
/// Ennemis ajoutés à chaque salle de combat par cierge de légion.
const LEGION_PER_CANDLE: u8 = 1;
/// Part de vie que chaque cierge d'endurance donne aux ennemis.
const ENDURANCE_PER_CANDLE: f32 = 0.3;
/// Part de dégâts que chaque cierge de mortification ajoute aux coups reçus.
const MORTIFICATION_PER_CANDLE: f32 = 0.5;
/// Part des soins que chaque cierge de jeûne retire.
const FASTING_PER_CANDLE: f32 = 0.5;

/// Deniers en plus par niveau de difficulté, en pour cent.
const COINS_PERCENT_PER_LEVEL: u32 = 10;

/// Une façon de rendre la run plus dure.
///
/// Les noms entre guillemets sont ceux du fichier de sauvegarde : les changer
/// ferait oublier leurs pénitences aux joueurs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Penance {
    /// Les ennemis se déplacent plus vite.
    #[serde(rename = "celerite")]
    Haste,
    /// Les salles de combat ont plus d'ennemis.
    #[serde(rename = "legion")]
    Legion,
    /// Les ennemis ont plus de vie.
    #[serde(rename = "endurance")]
    Endurance,
    /// Les coups reçus par le moine font plus mal.
    #[serde(rename = "mortification")]
    Mortification,
    /// Les soins rendent moins de vie.
    #[serde(rename = "jeune")]
    Fasting,
}

impl Penance {
    /// Toutes les pénitences, dans l'ordre où le monastère les présente.
    pub const ALL: [Self; 5] = [
        Self::Haste,
        Self::Legion,
        Self::Endurance,
        Self::Mortification,
        Self::Fasting,
    ];

    /// Son nom à l'écran (sans accent : la police par défaut n'en a pas).
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Haste => "Celerite",
            Self::Legion => "Legion",
            Self::Endurance => "Endurance",
            Self::Mortification => "Mortification",
            Self::Fasting => "Jeune",
        }
    }

    /// Ce qu'elle fait, en une ligne (sans accent, 52 caractères au plus).
    #[must_use]
    pub fn summary(self) -> &'static str {
        match self {
            Self::Haste => "Par cierge : ennemis 20 % plus rapides.",
            Self::Legion => "Par cierge : un ennemi de plus par salle.",
            Self::Endurance => "Par cierge : ennemis avec 30 % de vie en plus.",
            Self::Mortification => "Par cierge : tu prends 50 % de degats en plus.",
            Self::Fasting => "Les soins rendent deux fois moins de vie.",
        }
    }

    /// Nombre de cierges qu'on peut allumer pour elle.
    #[must_use]
    pub const fn max_candles(self) -> u8 {
        match self {
            Self::Fasting => 1,
            Self::Haste | Self::Legion | Self::Mortification => 2,
            Self::Endurance => 3,
        }
    }

    /// Sa place dans [`Penance::ALL`].
    const fn index(self) -> usize {
        self as usize
    }
}

/// Les cierges allumés pour chaque pénitence. Aucun au départ.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "BTreeMap<Penance, u8>", into = "BTreeMap<Penance, u8>")]
pub struct Penances {
    candles: [u8; Penance::ALL.len()],
}

impl From<BTreeMap<Penance, u8>> for Penances {
    /// Une pénitence absente n'a aucun cierge allumé ; un nombre trop grand
    /// est ramené au maximum.
    fn from(saved: BTreeMap<Penance, u8>) -> Self {
        let mut penances = Self::default();
        for (penance, candles) in saved {
            penances.candles[penance.index()] = candles.min(penance.max_candles());
        }
        penances
    }
}

impl From<Penances> for BTreeMap<Penance, u8> {
    fn from(penances: Penances) -> Self {
        Penance::ALL
            .into_iter()
            .map(|penance| (penance, penances.candles(penance)))
            .collect()
    }
}

impl Penances {
    /// Le niveau de difficulté quand tous les cierges sont allumés.
    #[must_use]
    pub fn max_level() -> u8 {
        Penance::ALL.into_iter().map(Penance::max_candles).sum()
    }

    /// Le niveau de difficulté : le nombre total de cierges allumés.
    #[must_use]
    pub fn level(&self) -> u8 {
        self.candles.iter().sum()
    }

    /// Nombre de cierges allumés pour `penance`.
    #[must_use]
    pub fn candles(&self, penance: Penance) -> u8 {
        self.candles[penance.index()]
    }

    /// Allume un cierge de plus pour `penance`, s'il en reste un éteint.
    pub fn light(&mut self, penance: Penance) {
        let candles = &mut self.candles[penance.index()];
        *candles = (*candles + 1).min(penance.max_candles());
    }

    /// Éteint un cierge de `penance`, s'il y en a un d'allumé.
    pub fn snuff(&mut self, penance: Penance) {
        let candles = &mut self.candles[penance.index()];
        *candles = candles.saturating_sub(1);
    }

    /// Par combien est multipliée la vitesse de marche des ennemis.
    #[must_use]
    pub fn enemy_speed_factor(&self) -> f32 {
        1.0 + HASTE_PER_CANDLE * self.strength(Penance::Haste)
    }

    /// Nombre d'ennemis ajoutés à chaque salle de combat.
    #[must_use]
    pub fn extra_enemies(&self) -> u8 {
        LEGION_PER_CANDLE * self.candles(Penance::Legion)
    }

    /// Par combien est multipliée la vie des ennemis.
    #[must_use]
    pub fn enemy_health_factor(&self) -> f32 {
        1.0 + ENDURANCE_PER_CANDLE * self.strength(Penance::Endurance)
    }

    /// Par combien sont multipliés les dégâts que reçoit le moine.
    #[must_use]
    pub fn damage_taken_factor(&self) -> f32 {
        1.0 + MORTIFICATION_PER_CANDLE * self.strength(Penance::Mortification)
    }

    /// Par combien sont multipliés les soins du moine.
    #[must_use]
    pub fn healing_factor(&self) -> f32 {
        1.0 - FASTING_PER_CANDLE * self.strength(Penance::Fasting)
    }

    /// Deniers en plus que laissent les ennemis, en pour cent.
    #[must_use]
    pub fn extra_coins_percent(&self) -> u32 {
        COINS_PERCENT_PER_LEVEL * u32::from(self.level())
    }

    fn strength(&self, penance: Penance) -> f32 {
        f32::from(self.candles(penance))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all_lit() -> Penances {
        let mut penances = Penances::default();
        for penance in Penance::ALL {
            for _ in 0..penance.max_candles() {
                penances.light(penance);
            }
        }
        penances
    }

    #[test]
    fn a_run_is_normal_without_penance() {
        let none = Penances::default();
        assert_eq!(none.level(), 0);
        assert_eq!(none.extra_enemies(), 0);
        assert_eq!(none.extra_coins_percent(), 0);
        for factor in [
            none.enemy_speed_factor(),
            none.enemy_health_factor(),
            none.damage_taken_factor(),
            none.healing_factor(),
        ] {
            assert!((factor - 1.0).abs() < 1e-6);
        }
    }

    #[test]
    fn every_candle_adds_one_to_the_level() {
        let mut penances = Penances::default();
        penances.light(Penance::Haste);
        penances.light(Penance::Endurance);
        assert_eq!(penances.level(), 2);
        penances.snuff(Penance::Haste);
        assert_eq!(penances.level(), 1);
        assert_eq!(penances.candles(Penance::Endurance), 1);
    }

    #[test]
    fn candles_stay_within_their_limits() {
        let mut penances = all_lit();
        assert_eq!(penances.level(), Penances::max_level());
        penances.light(Penance::Fasting);
        assert_eq!(penances, all_lit());

        let mut none = Penances::default();
        none.snuff(Penance::Legion);
        assert_eq!(none, Penances::default());
    }

    #[test]
    fn each_penance_makes_the_run_harder() {
        let hard = all_lit();
        assert!(hard.enemy_speed_factor() > 1.0);
        assert!(hard.extra_enemies() > 0);
        assert!(hard.enemy_health_factor() > 1.0);
        assert!(hard.damage_taken_factor() > 1.0);
        let healing = hard.healing_factor();
        assert!(healing > 0.0 && healing < 1.0);
        assert!(hard.extra_coins_percent() > 0);
    }

    #[test]
    fn a_save_cannot_go_over_the_limits() {
        let read = |json: &str| -> Penances { serde_json::from_str(json).expect("lisible") };
        assert_eq!(read("{}"), Penances::default());
        let penances = read(r#"{"jeune": 200, "legion": 1}"#);
        assert_eq!(penances.candles(Penance::Fasting), 1);
        assert_eq!(penances.level(), 2);
    }

    #[test]
    fn each_penance_knows_its_place() {
        for (index, penance) in Penance::ALL.into_iter().enumerate() {
            assert_eq!(penance.index(), index);
        }
    }
}
