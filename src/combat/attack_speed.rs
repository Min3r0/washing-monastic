//! La vitesse d'attaque du moine : elle fait passer le temps plus vite pour
//! ses armes, et seulement pour elles.
//!
//! Chaque arme garde ainsi ses propres durées, sans connaître les stats.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

/// Par combien est multipliée la vitesse des attaques du moine.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct AttackSpeed(pub f32);

impl Default for AttackSpeed {
    fn default() -> Self {
        Self(1.0)
    }
}

/// L'horloge des armes : à lire à la place de [`Time`] pour tout ce qui
/// rythme une attaque.
#[derive(SystemParam)]
pub(super) struct AttackClock<'w> {
    time: Res<'w, Time>,
    speed: Res<'w, AttackSpeed>,
}

impl AttackClock<'_> {
    /// Temps écoulé pour les armes depuis l'image précédente, en secondes.
    pub(super) fn delta_secs(&self) -> f32 {
        self.time.delta_secs() * self.speed.0
    }
}
