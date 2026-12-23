//! La garde du moine derrière son missel (logique pure) : il le lève, le tient
//! ouvert, pare, puis le baisse.

/// Temps pour lever le missel, en secondes : celui de l'animation.
pub(crate) const RAISE_SECONDS: f32 = 0.24;
/// Temps pour le baisser, en secondes : celui de l'animation.
pub(crate) const LOWER_SECONDS: f32 = 0.18;
/// Durée du geste de parade, en secondes : celle de l'animation.
pub(crate) const PARRY_SECONDS: f32 = 0.35;

/// Ce que le moine fait du missel, et depuis combien de secondes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MissalGesture {
    /// Il le lève : il est déjà protégé.
    Raising(f32),
    /// Il le tient ouvert devant lui.
    Guarding(f32),
    /// Il vient de parer un coup.
    Parrying(f32),
    /// Il le baisse : il n'est plus protégé.
    Lowering(f32),
}

impl MissalGesture {
    /// Vrai si le missel protège le moine.
    pub(super) fn is_up(self) -> bool {
        !matches!(self, Self::Lowering(_))
    }

    /// Le geste après `delta_secs` secondes. `wanted` dit si le joueur garde
    /// le bouton appuyé.
    ///
    /// Lever le missel et parer vont au bout, même s'il le relâche.
    pub(super) fn next(self, delta_secs: f32, wanted: bool) -> Option<Self> {
        let held = if wanted {
            Self::Guarding(0.0)
        } else {
            Self::Lowering(0.0)
        };
        match self {
            Self::Raising(elapsed) if elapsed + delta_secs < RAISE_SECONDS => {
                Some(Self::Raising(elapsed + delta_secs))
            }
            Self::Parrying(elapsed) if elapsed + delta_secs < PARRY_SECONDS => {
                Some(Self::Parrying(elapsed + delta_secs))
            }
            Self::Guarding(elapsed) if wanted => Some(Self::Guarding(elapsed + delta_secs)),
            Self::Raising(_) | Self::Parrying(_) | Self::Guarding(_) => Some(held),
            Self::Lowering(elapsed) => {
                let elapsed = elapsed + delta_secs;
                (elapsed < LOWER_SECONDS).then_some(Self::Lowering(elapsed))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::MissalGesture::{Guarding, Lowering, Parrying, Raising};
    use super::*;

    const FRAME: f32 = 0.05;

    fn play(mut gesture: MissalGesture, frames: usize, wanted: bool) -> Option<MissalGesture> {
        for _ in 0..frames {
            gesture = gesture.next(FRAME, wanted)?;
        }
        Some(gesture)
    }

    #[test]
    fn it_stays_open_as_long_as_wanted() {
        assert!(matches!(play(Raising(0.0), 100, true), Some(Guarding(_))));
    }

    #[test]
    fn a_tap_raises_it_fully_then_lowers_it() {
        assert!(matches!(play(Raising(0.0), 3, false), Some(Raising(_))));
        assert_eq!(play(Raising(0.0), 5, false), Some(Lowering(0.0)));
        assert_eq!(play(Raising(0.0), 20, false), None);
    }

    #[test]
    fn he_guards_again_after_a_parry() {
        assert_eq!(play(Parrying(0.0), 7, true), Some(Guarding(0.0)));
    }

    #[test]
    fn only_a_lowered_missal_does_not_protect() {
        for gesture in [Raising(0.0), Guarding(0.0), Parrying(0.0)] {
            assert!(gesture.is_up());
        }
        assert!(!Lowering(0.0).is_up());
    }
}
