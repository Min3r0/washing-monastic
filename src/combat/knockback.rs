//! Recul : un ennemi repoussé glisse un court instant, vite puis de plus en
//! plus lentement.
//!
//! Seules les entités qui portent un [`Knockback`] reculent : le boss, trop
//! lourd, n'en a pas. Ce sont les murs du donjon qui les arrêtent.

use bevy::prelude::*;

use super::CombatSet;

/// Fait reculer les entités repoussées.
pub(super) struct KnockbackPlugin;

impl Plugin for KnockbackPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            slide_pushed_bodies.in_set(CombatSet::MoveProjectiles),
        );
    }
}

/// Durée d'un recul, en secondes.
const SLIDE_SECONDS: f32 = 0.25;

/// Une entité qu'on peut repousser, et le recul en cours.
#[derive(Component, Debug, Default, Clone, Copy, PartialEq)]
pub struct Knockback {
    /// Direction et longueur du recul entier, en pixels.
    push: Vec2,
    /// Temps de recul restant, en secondes (0 : elle ne recule pas).
    remaining: f32,
}

impl Knockback {
    /// Repousse l'entité de `push` pixels. Un nouveau recul remplace celui
    /// qui était en cours.
    pub(super) fn start(&mut self, push: Vec2) {
        self.push = push;
        self.remaining = SLIDE_SECONDS;
    }

    fn is_sliding(&self) -> bool {
        self.remaining > 0.0
    }

    /// Avance de `delta_secs` secondes et renvoie le déplacement.
    fn advance(&mut self, delta_secs: f32) -> Vec2 {
        let before = self.push_left();
        self.remaining = (self.remaining - delta_secs).max(0.0);
        before - self.push_left()
    }

    /// Le recul qu'il reste à faire. Le carré le fait ralentir peu à peu.
    fn push_left(&self) -> Vec2 {
        self.push * (self.remaining / SLIDE_SECONDS).powi(2)
    }
}

fn slide_pushed_bodies(time: Res<Time>, mut bodies: Query<(&mut Transform, &mut Knockback)>) {
    for (mut transform, mut knockback) in &mut bodies {
        if knockback.is_sliding() {
            transform.translation += knockback.advance(time.delta_secs()).extend(0.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PUSH: Vec2 = Vec2::new(80.0, -20.0);

    #[test]
    fn a_push_goes_all_the_way_whatever_the_frame_rate() {
        for frame in [0.004, 0.016, 0.07, 1.0] {
            let mut knockback = Knockback::default();
            knockback.start(PUSH);
            let mut moved = Vec2::ZERO;
            while knockback.is_sliding() {
                moved += knockback.advance(frame);
            }
            assert!(moved.distance(PUSH) < 1e-2, "{moved} à {frame} s par image");
        }
    }

    #[test]
    fn it_slows_down() {
        let mut knockback = Knockback::default();
        knockback.start(PUSH);
        let first = knockback.advance(SLIDE_SECONDS / 4.0);
        let second = knockback.advance(SLIDE_SECONDS / 4.0);
        assert!(first.length() > second.length());
    }

    #[test]
    fn without_a_push_nothing_moves() {
        assert_eq!(Knockback::default().advance(0.1), Vec2::ZERO);
    }
}
