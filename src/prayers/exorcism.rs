//! Exorcisme : une onde de lumière part du moine et blesse d'un coup tous
//! les ennemis proches.

use bevy::prelude::*;

use crate::combat::{Health, Hitbox};
use crate::enemies::Enemy;
use crate::player::Player;

/// Portée de l'onde, en pixels : celle de son dessin.
const EXORCISM_REACH: f32 = 230.0;
/// Points de vie retirés : de quoi abattre d'un coup les petits ennemis.
const EXORCISM_DAMAGE: f32 = 4.0;

/// Les ennemis que l'exorcisme peut toucher.
pub(super) type ExorcismTargets<'w, 's> = Query<
    'w,
    's,
    (&'static Transform, &'static Hitbox, &'static mut Health),
    (With<Enemy>, Without<Player>),
>;

/// Vrai si l'onde partie de `center` toucherait au moins un ennemi.
pub(super) fn reaches_someone(center: Vec2, enemies: &ExorcismTargets) -> bool {
    enemies
        .iter()
        .any(|(transform, hitbox, health)| is_struck(center, transform, *hitbox, health))
}

/// Blesse tous les ennemis à portée de `center`, `power` fois plus fort que
/// de base.
pub(super) fn strike(center: Vec2, power: f32, enemies: &mut ExorcismTargets) {
    for (transform, hitbox, mut health) in enemies {
        if is_struck(center, transform, *hitbox, &health) {
            health.take_damage(EXORCISM_DAMAGE * power);
        }
    }
}

fn is_struck(center: Vec2, transform: &Transform, hitbox: Hitbox, health: &Health) -> bool {
    let wave = Hitbox {
        radius: EXORCISM_REACH,
    };
    !health.is_dead() && wave.overlaps(center, hitbox, transform.translation.truncate())
}
