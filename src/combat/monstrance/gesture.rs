//! Le geste du moine : il lève l'ostensoir, le tient, puis le baisse
//! (logique pure).

/// Temps pour lever l'ostensoir, en secondes : celui de l'animation.
pub(crate) const RAISE_SECONDS: f32 = 0.26;
/// Temps pour le baisser, en secondes : celui de l'animation.
pub(crate) const LOWER_SECONDS: f32 = 0.28;

/// Ce que le moine fait de l'ostensoir, et depuis combien de secondes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MonstranceGesture {
    /// Il le lève : le rayon ne brille pas encore.
    Raising(f32),
    /// Il le tient levé et le rayon brille.
    Shining(f32),
    /// Il le baisse : le rayon est éteint.
    Lowering(f32),
}

/// Le geste après `delta_secs` secondes. `wanted` dit si le joueur attaque.
///
/// Un ostensoir qu'on lève va jusqu'en haut, même si le joueur relâche le
/// bouton. S'il attaque pendant qu'on le baisse, il remonte d'où il est.
pub(super) fn next(
    gesture: Option<MonstranceGesture>,
    delta_secs: f32,
    wanted: bool,
) -> Option<MonstranceGesture> {
    use MonstranceGesture::{Lowering, Raising, Shining};
    match gesture {
        None => wanted.then_some(Raising(0.0)),
        Some(Raising(elapsed)) if elapsed + delta_secs < RAISE_SECONDS => {
            Some(Raising(elapsed + delta_secs))
        }
        Some(Raising(_)) if wanted => Some(Shining(0.0)),
        Some(Shining(elapsed)) if wanted => Some(Shining(elapsed + delta_secs)),
        Some(Raising(_) | Shining(_)) => Some(Lowering(0.0)),
        Some(Lowering(elapsed)) if wanted => {
            let still_up = (1.0 - elapsed / LOWER_SECONDS).max(0.0);
            Some(Raising(still_up * RAISE_SECONDS))
        }
        Some(Lowering(elapsed)) => {
            let elapsed = elapsed + delta_secs;
            (elapsed < LOWER_SECONDS).then_some(Lowering(elapsed))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::MonstranceGesture::{Lowering, Raising, Shining};
    use super::*;

    const FRAME: f32 = 0.05;

    fn play(
        mut gesture: Option<MonstranceGesture>,
        frames: usize,
        wanted: bool,
    ) -> Option<MonstranceGesture> {
        for _ in 0..frames {
            gesture = next(gesture, FRAME, wanted);
        }
        gesture
    }

    #[test]
    fn it_shines_once_raised_and_as_long_as_wanted() {
        assert_eq!(play(None, 1, true), Some(Raising(0.0)));
        assert!(matches!(play(None, 100, true), Some(Shining(_))));
    }

    #[test]
    fn a_tap_raises_then_lowers_without_shining() {
        let mut gesture = play(None, 1, true);
        let mut lowered = false;
        while gesture.is_some() {
            assert!(!matches!(gesture, Some(Shining(_))));
            lowered |= matches!(gesture, Some(Lowering(_)));
            gesture = next(gesture, FRAME, false);
        }
        assert!(lowered);
    }

    #[test]
    fn attacking_again_raises_it_from_where_it_is() {
        let halfway = Some(Lowering(LOWER_SECONDS / 2.0));
        assert_eq!(
            next(halfway, FRAME, true),
            Some(Raising(RAISE_SECONDS / 2.0))
        );
    }
}
