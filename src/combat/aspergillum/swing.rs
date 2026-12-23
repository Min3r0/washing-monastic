//! Le coup de goupillon (logique pure) : le moine lève le bras, l'eau part,
//! puis il se remet en garde.

use bevy::prelude::*;

/// Temps entre l'ordre d'attaquer et le départ de l'eau, en secondes : assez
/// court pour que l'arme réponde tout de suite.
const WINDUP_SECONDS: f32 = 0.15;
/// Temps que met le bras à revenir après le coup, en secondes.
const FOLLOW_THROUGH_SECONDS: f32 = 0.35;
/// Temps entre le départ de l'eau et le coup suivant, en secondes. Plus long
/// que le retour du bras : on voit chaque coup.
const RECOVERY_SECONDS: f32 = 0.45;

/// Permet à une entité (le moine) de donner des coups de goupillon.
#[derive(Component, Debug, Default)]
pub struct AspergillumSwing {
    stage: Stage,
}

/// Où en est le coup, et depuis combien de temps, en secondes.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
enum Stage {
    #[default]
    Ready,
    /// Le bras se lève : l'eau partira vers `direction`.
    WindingUp { elapsed: f32, direction: Vec2 },
    /// L'eau est partie.
    Recovering { elapsed: f32 },
}

impl AspergillumSwing {
    /// Temps par rapport au départ de l'eau, en secondes : négatif avant,
    /// positif après. `None` si le moine ne fait pas de geste.
    #[must_use]
    pub fn since_splash(&self) -> Option<f32> {
        match self.stage {
            Stage::WindingUp { elapsed, .. } => Some(elapsed - WINDUP_SECONDS),
            Stage::Recovering { elapsed } if elapsed < FOLLOW_THROUGH_SECONDS => Some(elapsed),
            Stage::Ready | Stage::Recovering { .. } => None,
        }
    }

    /// Avance de `delta_secs` secondes. `wanted` dit si le joueur attaque,
    /// `aimed` vers où il vise.
    ///
    /// Renvoie la direction de l'eau si elle part à cette image. Un coup
    /// commencé va au bout, même si le joueur relâche le bouton.
    pub(super) fn advance(
        &mut self,
        delta_secs: f32,
        wanted: bool,
        aimed: Option<Vec2>,
    ) -> Option<Vec2> {
        match &mut self.stage {
            Stage::Ready => {
                if let Some(direction) = aimed.filter(|_| wanted) {
                    self.stage = Stage::WindingUp {
                        elapsed: 0.0,
                        direction,
                    };
                }
            }
            Stage::WindingUp { elapsed, direction } => {
                *elapsed += delta_secs;
                *direction = aimed.unwrap_or(*direction);
                if *elapsed >= WINDUP_SECONDS {
                    let splashed = *direction;
                    self.stage = Stage::Recovering { elapsed: 0.0 };
                    return Some(splashed);
                }
            }
            Stage::Recovering { elapsed } => {
                *elapsed += delta_secs;
                if *elapsed >= RECOVERY_SECONDS {
                    self.stage = Stage::Ready;
                }
            }
        }
        None
    }

    /// Abandonne un coup dont l'eau n'est pas encore partie.
    pub(super) fn cancel(&mut self) {
        if matches!(self.stage, Stage::WindingUp { .. }) {
            self.stage = Stage::Ready;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f32 = 0.02;

    #[test]
    fn a_tap_is_enough_to_splash() {
        let mut swing = AspergillumSwing::default();
        assert_eq!(swing.advance(FRAME, true, Some(Vec2::X)), None);
        // Le bouton et le stick sont relâchés : l'eau part quand même, une fois.
        let splashes: Vec<Vec2> = (0..100)
            .filter_map(|_| swing.advance(FRAME, false, None))
            .collect();
        assert_eq!(splashes, vec![Vec2::X]);
    }

    #[test]
    fn the_water_goes_where_he_aims_when_it_leaves() {
        let mut swing = AspergillumSwing::default();
        swing.advance(FRAME, true, Some(Vec2::X));
        let splash = (0..100).find_map(|_| swing.advance(FRAME, true, Some(Vec2::Y)));
        assert_eq!(splash, Some(Vec2::Y));
    }

    #[test]
    fn holding_the_button_repeats_separate_gestures() {
        let mut swing = AspergillumSwing::default();
        let mut splashes = 0;
        let mut pauses = 0;
        let mut was_moving = false;
        for _ in 0..200 {
            splashes += usize::from(swing.advance(FRAME, true, Some(Vec2::X)).is_some());
            let is_moving = swing.since_splash().is_some();
            pauses += usize::from(was_moving && !is_moving);
            was_moving = is_moving;
        }
        assert!((5..=7).contains(&splashes), "{splashes} coups en 4 s");
        // Entre deux coups, le geste s'arrête : l'animation peut recommencer.
        assert!(pauses >= splashes - 1);
    }

    #[test]
    fn a_cancelled_swing_does_not_splash() {
        let mut swing = AspergillumSwing::default();
        swing.advance(FRAME, true, Some(Vec2::X));
        swing.cancel();
        assert_eq!(swing.since_splash(), None);
        assert!((0..100).all(|_| swing.advance(FRAME, false, None).is_none()));
    }
}
