//! Les prières du jeu, et les deux que le moine emporte.
//!
//! Pour ajouter une prière : une variante de [`Prayer`], son prix, son nom,
//! son icône, sa place dans [`Prayer::ALL`], et son effet dans `prayers`.

use bevy::prelude::*;

use crate::controls::{PRAYER_SLOTS, PrayerIntent};

/// Une prière.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Prayer {
    /// Les coups du moine font plus mal pendant un moment.
    Blessing,
    /// Un bouclier arrête les prochains coups.
    Protection,
    /// Rend des points de vie.
    Healing,
    /// Une onde de lumière blesse tous les ennemis proches.
    Exorcism,
}

impl Prayer {
    /// Toutes les prières, dans l'ordre où on les fait défiler.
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
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Blessing => "Benediction",
            Self::Protection => "Protection",
            Self::Healing => "Guerison",
            Self::Exorcism => "Exorcisme",
        }
    }

    /// Nom de la planche de son icône.
    pub(super) fn icon_name(self) -> &'static str {
        match self {
            Self::Blessing => "icone-benediction",
            Self::Protection => "icone-protection",
            Self::Healing => "icone-guerison",
            Self::Exorcism => "icone-exorcisme",
        }
    }

    /// Toutes les prières en commençant par celle qui suit `self`.
    fn following(self) -> impl Iterator<Item = Self> {
        Self::ALL
            .into_iter()
            .cycle()
            .skip_while(move |prayer| *prayer != self)
            .skip(1)
            .take(Self::ALL.len())
    }
}

/// Les prières emportées par le moine, toutes différentes. Elles sont
/// gardées d'une run à l'autre.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct EquippedPrayers(pub(super) [Prayer; PRAYER_SLOTS]);

impl Default for EquippedPrayers {
    fn default() -> Self {
        Self([Prayer::Blessing, Prayer::Healing])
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

    /// Met dans la case `slot` la prière suivante, en sautant celles que le
    /// moine emporte déjà.
    pub fn change(&mut self, slot: usize) {
        let equipped = self.0;
        if let Some(prayer) = self.0.get_mut(slot)
            && let Some(next) = prayer
                .following()
                .find(|candidate| !equipped.contains(candidate))
        {
            *prayer = next;
        }
    }
}

/// Provisoire : change de prière en pleine run, en attendant le monastère.
pub(super) fn change_prayers(
    intent: Res<PrayerIntent>,
    time: Res<Time<Virtual>>,
    mut equipped: ResMut<EquippedPrayers>,
) {
    // Pas sous l'écran de fin, où le jeu est figé.
    if time.is_paused() {
        return;
    }
    for (slot, _) in intent
        .change
        .iter()
        .enumerate()
        .filter(|(_, wanted)| **wanted)
    {
        equipped.change(slot);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changing_skips_the_prayer_of_the_other_slot() {
        let mut equipped = EquippedPrayers::default();
        let mut seen = Vec::new();
        for _ in 0..4 {
            equipped.change(0);
            seen.extend(equipped.get(0));
            assert_eq!(equipped.get(1), Some(Prayer::Healing));
        }
        assert_eq!(
            seen,
            vec![
                Prayer::Protection,
                Prayer::Exorcism,
                Prayer::Blessing,
                Prayer::Protection
            ]
        );
    }

    #[test]
    fn an_unknown_slot_changes_nothing() {
        let mut equipped = EquippedPrayers::default();
        equipped.change(PRAYER_SLOTS);
        assert_eq!(equipped, EquippedPrayers::default());
    }
}
