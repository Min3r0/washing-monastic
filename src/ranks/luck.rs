//! La chance du moine : les tirages au sort de la stat « Grâce ».

use std::time::{SystemTime, UNIX_EPOCH};

use bevy::prelude::*;

use crate::rng::SeededRng;

/// Tire au sort les coups critiques et le meilleur butin.
///
/// À part de la graine de l'étage : l'étage reste le même pour tous ceux qui
/// partagent sa graine, quelle que soit leur chance.
#[derive(Resource, Debug)]
pub struct Luck(SeededRng);

impl Default for Luck {
    /// Des tirages différents à chaque lancement, d'après l'heure actuelle.
    fn default() -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.subsec_nanos());
        Self(SeededRng::new(u64::from(nanos)))
    }
}

impl Luck {
    /// Vrai avec une probabilité de `chance`, de 0 (jamais) à 1 (toujours).
    pub fn smiles(&mut self, chance: f32) -> bool {
        self.0.range_f32(0.0, 1.0) < chance
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn luck_follows_the_odds() {
        let mut luck = Luck(SeededRng::new(7));
        assert!((0..100).all(|_| !luck.smiles(0.0)));
        assert!((0..100).all(|_| luck.smiles(1.0)));
        let wins = (0..1000).filter(|_| luck.smiles(0.25)).count();
        assert!((200..300).contains(&wins), "{wins} sur 1000");
    }
}
