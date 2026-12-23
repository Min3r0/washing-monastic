//! Les prières du jeu, et les deux que le moine emporte.
//!
//! Pour ajouter une prière : une variante de [`Prayer`], son prix, son nom,
//! son résumé, son icône, sa place dans [`Prayer::ALL`], et son effet dans
//! `prayers`. Le monastère lui donne tout seul un lutrin.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::controls::PRAYER_SLOTS;

/// Une prière.
///
/// Les noms entre guillemets sont ceux du fichier de sauvegarde : les changer
/// ferait oublier leurs prières aux joueurs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Prayer {
    /// Les coups du moine font plus mal pendant un moment.
    #[serde(rename = "benediction")]
    Blessing,
    /// Un bouclier arrête les prochains coups.
    #[serde(rename = "protection")]
    Protection,
    /// Rend des points de vie.
    #[serde(rename = "guerison")]
    Healing,
    /// Une onde de lumière blesse tous les ennemis proches.
    #[serde(rename = "exorcisme")]
    Exorcism,
}

impl Prayer {
    /// Toutes les prières, dans l'ordre où le monastère les expose.
    pub const ALL: [Self; 4] = [
        Self::Blessing,
        Self::Protection,
        Self::Healing,
        Self::Exorcism,
    ];

    /// Prix de la prière, en points de foi (la jauge en contient 100).
    #[must_use]
    pub fn cost(self) -> u32 {
        match self {
            Self::Blessing | Self::Protection => 40,
            Self::Exorcism => 50,
            Self::Healing => 60,
        }
    }

    /// Nom affiché à l'écran, sans accent : la police par défaut de Bevy ne
    /// les a pas.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Blessing => "Benediction",
            Self::Protection => "Protection",
            Self::Healing => "Guerison",
            Self::Exorcism => "Exorcisme",
        }
    }

    /// Ce que fait la prière, en une ligne, sans accent non plus.
    #[must_use]
    pub fn summary(self) -> &'static str {
        match self {
            Self::Blessing => "Des coups plus forts pendant un moment.",
            Self::Protection => "Une bulle arrete les prochains coups.",
            Self::Healing => "Rend des points de vie.",
            Self::Exorcism => "Une onde de lumiere blesse les ennemis proches.",
        }
    }

    /// Nom de la planche de son icône : en couleur, puis grise.
    #[must_use]
    pub fn icon_name(self) -> &'static str {
        match self {
            Self::Blessing => "icone-benediction",
            Self::Protection => "icone-protection",
            Self::Healing => "icone-guerison",
            Self::Exorcism => "icone-exorcisme",
        }
    }
}

/// Les prières emportées par le moine, toutes différentes. Elles sont
/// gardées d'une run à l'autre.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "[Prayer; PRAYER_SLOTS]")]
pub struct EquippedPrayers(pub(super) [Prayer; PRAYER_SLOTS]);

impl Default for EquippedPrayers {
    fn default() -> Self {
        Self([Prayer::Blessing, Prayer::Healing])
    }
}

impl TryFrom<[Prayer; PRAYER_SLOTS]> for EquippedPrayers {
    type Error = &'static str;

    /// Refuse d'emporter deux fois la même prière.
    fn try_from(prayers: [Prayer; PRAYER_SLOTS]) -> Result<Self, Self::Error> {
        let repeated = prayers
            .iter()
            .enumerate()
            .any(|(slot, prayer)| prayers[..slot].contains(prayer));
        if repeated {
            return Err("la même prière est emportée deux fois");
        }
        Ok(Self(prayers))
    }
}

impl EquippedPrayers {
    /// Les prières emportées, case par case.
    pub fn iter(&self) -> impl Iterator<Item = Prayer> {
        self.0.into_iter()
    }

    /// La prière de la case `slot`.
    #[must_use]
    pub fn get(&self, slot: usize) -> Option<Prayer> {
        self.0.get(slot).copied()
    }

    /// Met `prayer` dans la case `slot`. Si le moine l'emportait déjà dans
    /// une autre case, les deux prières échangent leur place.
    pub fn equip(&mut self, slot: usize, prayer: Prayer) {
        let Some(replaced) = self.get(slot) else {
            return;
        };
        for equipped in &mut self.0 {
            if *equipped == prayer {
                *equipped = replaced;
            }
        }
        self.0[slot] = prayer;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_prayer_replaces_the_one_of_its_slot() {
        let mut equipped = EquippedPrayers::default();
        equipped.equip(0, Prayer::Exorcism);
        assert_eq!(
            equipped,
            EquippedPrayers([Prayer::Exorcism, Prayer::Healing])
        );
    }

    #[test]
    fn a_prayer_is_never_equipped_twice() {
        let mut equipped = EquippedPrayers::default();
        equipped.equip(0, Prayer::Healing);
        assert_eq!(
            equipped,
            EquippedPrayers([Prayer::Healing, Prayer::Blessing])
        );
        equipped.equip(0, Prayer::Healing);
        assert_eq!(
            equipped,
            EquippedPrayers([Prayer::Healing, Prayer::Blessing])
        );
    }

    #[test]
    fn an_unknown_slot_changes_nothing() {
        let mut equipped = EquippedPrayers::default();
        equipped.equip(PRAYER_SLOTS, Prayer::Exorcism);
        assert_eq!(equipped, EquippedPrayers::default());
    }
}
