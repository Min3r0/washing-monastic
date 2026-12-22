//! Les gestes du moine qui se sert de la patène (logique pure) : il arme son
//! bras, lance, attend les mains vides, puis rattrape.

use bevy::prelude::*;

/// Temps entre l'ordre de lancer et le départ de la patène, en secondes :
/// assez court pour que l'arme réponde tout de suite.
const WINDUP_SECONDS: f32 = 0.12;
/// Temps que met le bras à retomber après le lancer, en secondes.
const FOLLOW_THROUGH_SECONDS: f32 = 0.31;
/// Durée du rattrapage, en secondes, avant de pouvoir relancer.
const CATCH_SECONDS: f32 = 0.23;

/// Permet à une entité (le moine) de lancer une patène et de la rattraper.
#[derive(Component, Debug, Default)]
pub struct PatenThrower {
    hold: Hold,
}

/// Où est la patène, et depuis combien de temps, en secondes.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
enum Hold {
    #[default]
    InHand,
    /// Le bras s'arme : la patène partira vers `direction`.
    WindingUp { elapsed: f32, direction: Vec2 },
    /// La patène vole.
    Away { elapsed: f32 },
    /// Le moine vient de la rattraper.
    Caught { elapsed: f32 },
}

/// Le geste en cours, pour accorder l'animation du moine.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PatenGesture {
    /// Il lance. Temps par rapport au départ de la patène, en secondes :
    /// négatif avant, positif après.
    Throwing(f32),
    /// Il rattrape la patène depuis ce nombre de secondes.
    Catching(f32),
}

impl PatenThrower {
    /// Vrai quand la patène vole.
    #[must_use]
    pub fn is_empty_handed(&self) -> bool {
        matches!(self.hold, Hold::Away { .. })
    }

    /// Le geste en cours, s'il y en a un.
    #[must_use]
    pub fn gesture(&self) -> Option<PatenGesture> {
        match self.hold {
            Hold::WindingUp { elapsed, .. } => {
                Some(PatenGesture::Throwing(elapsed - WINDUP_SECONDS))
            }
            Hold::Away { elapsed } if elapsed < FOLLOW_THROUGH_SECONDS => {
                Some(PatenGesture::Throwing(elapsed))
            }
            Hold::Caught { elapsed } => Some(PatenGesture::Catching(elapsed)),
            Hold::InHand | Hold::Away { .. } => None,
        }
    }

    /// Avance de `delta_secs` secondes. `wanted` dit si le joueur attaque,
    /// `aimed` vers où il vise.
    ///
    /// Renvoie la direction de la patène si elle part à cette image. Un
    /// lancer commencé va au bout, même si le joueur relâche le bouton.
    pub(super) fn advance(
        &mut self,
        delta_secs: f32,
        wanted: bool,
        aimed: Option<Vec2>,
    ) -> Option<Vec2> {
        match &mut self.hold {
            Hold::InHand => {
                if let Some(direction) = aimed.filter(|_| wanted) {
                    self.hold = Hold::WindingUp {
                        elapsed: 0.0,
                        direction,
                    };
                }
            }
            Hold::WindingUp { elapsed, direction } => {
                *elapsed += delta_secs;
                *direction = aimed.unwrap_or(*direction);
                if *elapsed >= WINDUP_SECONDS {
                    let thrown = *direction;
                    self.hold = Hold::Away { elapsed: 0.0 };
                    return Some(thrown);
                }
            }
            Hold::Away { elapsed } => *elapsed += delta_secs,
            Hold::Caught { elapsed } => {
                *elapsed += delta_secs;
                if *elapsed >= CATCH_SECONDS {
                    self.hold = Hold::InHand;
                }
            }
        }
        None
    }

    /// Rattrape la patène.
    pub(super) fn catch(&mut self) {
        self.hold = Hold::Caught { elapsed: 0.0 };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f32 = 0.05;

    #[test]
    fn a_tap_is_enough_to_throw() {
        let mut thrower = PatenThrower::default();
        assert_eq!(thrower.advance(FRAME, true, Some(Vec2::X)), None);
        // Le bouton et le stick sont relâchés : la patène part quand même.
        let thrown = (0..4).find_map(|_| thrower.advance(FRAME, false, None));
        assert_eq!(thrown, Some(Vec2::X));
        assert!(thrower.is_empty_handed());
    }

    #[test]
    fn he_must_catch_it_before_throwing_again() {
        let mut thrower = PatenThrower::default();
        let throws = |thrower: &mut PatenThrower, frames: usize| {
            (0..frames)
                .filter_map(|_| thrower.advance(FRAME, true, Some(Vec2::X)))
                .count()
        };
        assert_eq!(throws(&mut thrower, 100), 1);
        thrower.catch();
        assert!(!thrower.is_empty_handed());
        assert_eq!(throws(&mut thrower, 100), 1);
    }

    #[test]
    fn gestures_follow_the_throw() {
        let mut thrower = PatenThrower::default();
        assert_eq!(thrower.gesture(), None);
        thrower.advance(FRAME, true, Some(Vec2::X));
        assert_eq!(
            thrower.gesture(),
            Some(PatenGesture::Throwing(-WINDUP_SECONDS))
        );
        for _ in 0..20 {
            thrower.advance(FRAME, false, None);
        }
        assert_eq!(thrower.gesture(), None, "le bras est retombé");
        thrower.catch();
        assert_eq!(thrower.gesture(), Some(PatenGesture::Catching(0.0)));
    }
}
