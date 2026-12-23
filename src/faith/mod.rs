//! La foi : le moine en gagne à chaque ennemi vaincu, et la dépense pour ses prières.
//!
//! - ce fichier tient les comptes ([`Faith`], portée par le moine) ;
//! - `wisp` : la flamme qui quitte un ennemi vaincu et vole vers le moine ;
//! - `orb` affiche la réserve en bas à gauche de l'écran.
//!
//! La foi est propre à la run : le moine suivant repart de zéro.

use bevy::prelude::*;

use crate::combat::CombatSet;

mod orb;
mod wisp;

pub use orb::FaithOrb;
pub use wisp::FaithWisp;

/// Récompense les ennemis vaincus en foi et affiche la réserve du moine.
pub struct FaithPlugin;

impl Plugin for FaithPlugin {
    fn build(&self, app: &mut App) {
        // Entre les coups et le retrait des morts : on voit encore qui tombe.
        app.configure_sets(
            Update,
            FaithSet::Gain
                .after(CombatSet::ResolveHits)
                .before(CombatSet::Cleanup),
        )
        .add_plugins((wisp::WispPlugin, orb::OrbPlugin));
    }
}

/// Étapes de la foi à chaque image.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum FaithSet {
    /// Le moine reçoit la foi des ennemis vaincus. Ce qui la dépense se place après.
    Gain,
}

/// La réserve de foi du moine.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Faith {
    current: u32,
    max: u32,
}

/// La foi que rapporte un ennemi quand il est vaincu.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct FaithReward(pub u32);

impl Faith {
    /// Une réserve vide, qui peut contenir `max` de foi.
    #[must_use]
    pub fn new(max: u32) -> Self {
        Self { current: 0, max }
    }

    /// Foi disponible.
    #[must_use]
    pub fn current(&self) -> u32 {
        self.current
    }

    /// Foi que la réserve peut contenir.
    #[must_use]
    pub fn max(&self) -> u32 {
        self.max
    }

    /// Remplissage de la réserve, de 0 (vide) à 1 (pleine).
    #[must_use]
    pub fn fraction(&self) -> f32 {
        if self.max == 0 {
            return 0.0;
        }
        let as_float = |n: u32| f32::from(u16::try_from(n).unwrap_or(u16::MAX));
        as_float(self.current) / as_float(self.max)
    }

    /// Ajoute `amount` de foi. Ce qui dépasse de la réserve est perdu.
    pub fn gain(&mut self, amount: u32) {
        self.current = self.current.saturating_add(amount).min(self.max);
    }

    /// Dépense `cost` de foi si le moine en a assez, sinon ne retire rien.
    ///
    /// Renvoie vrai si la foi a été dépensée.
    #[must_use = "sans assez de foi, rien n'est dépensé : il faut vérifier"]
    pub fn try_spend(&mut self, cost: u32) -> bool {
        match self.current.checked_sub(cost) {
            Some(left) => {
                self.current = left;
                true
            }
            None => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_reserve_starts_empty_and_fills_up() {
        let mut faith = Faith::new(100);
        assert_eq!(faith.current(), 0);
        faith.gain(25);
        assert_eq!(faith.current(), 25);
        assert!((faith.fraction() - 0.25).abs() < 1e-6);
    }

    #[test]
    fn faith_never_exceeds_the_reserve() {
        let mut faith = Faith::new(100);
        faith.gain(90);
        faith.gain(u32::MAX);
        assert_eq!(faith.current(), faith.max());
    }

    #[test]
    fn spending_takes_the_exact_cost() {
        let mut faith = Faith::new(100);
        faith.gain(40);
        assert!(faith.try_spend(40));
        assert_eq!(faith.current(), 0);
    }

    #[test]
    fn spending_without_enough_faith_takes_nothing() {
        let mut faith = Faith::new(100);
        faith.gain(39);
        assert!(!faith.try_spend(40));
        assert_eq!(faith.current(), 39);
    }

    #[test]
    fn a_reserve_without_room_is_harmless() {
        assert!(Faith::new(0).fraction().abs() < 1e-6);
    }
}
