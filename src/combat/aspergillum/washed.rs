//! « Lavé » : un ennemi aspergé d'eau bénite est fragile pendant quelques
//! secondes. Tous les coups lui font plus mal, quelle que soit l'arme.

use bevy::prelude::*;

use super::AspergillumClips;
use crate::combat::upgrades::Levels;
use crate::combat::{CombatSet, Health, Hitbox};
use crate::sprites::SpriteAnimation;

/// Durée de l'état « lavé », en secondes.
const WASHED_SECONDS: f32 = 3.0;
/// Par combien sont multipliés les dégâts reçus par un ennemi lavé, à chaque
/// niveau.
pub(in crate::combat) const WASHED_DAMAGE_FACTOR: Levels<f32> = [1.5, 1.65, 1.8, 2.0];
/// Rayon des ennemis pour lesquels les gouttes sont dessinées, en pixels :
/// elles sont agrandies autour des plus gros.
const DROPS_BODY_RADIUS: f32 = 18.0;
/// Les gouttes sont dessinées juste devant l'ennemi.
const DROPS_DEPTH: f32 = 0.001;

/// Fait sécher les ennemis lavés.
pub(super) struct WashedPlugin;

impl Plugin for WashedPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, dry_washed_enemies.in_set(CombatSet::Tick));
    }
}

/// Un ennemi lavé.
#[derive(Component, Debug)]
pub(super) struct Washed {
    /// Temps restant avant qu'il soit sec, en secondes.
    remaining: f32,
    /// Les gouttes qui l'entourent.
    drops: Entity,
}

/// Lave l'ennemi `target`, ou le relave s'il l'était déjà (`washed`) : il
/// repart pour la durée entière. Sa fragilité se règle à part, avec
/// [`set_washed_factor`].
pub(super) fn wash(
    commands: &mut Commands,
    clips: &AspergillumClips,
    target: Entity,
    hitbox: Hitbox,
    washed: Option<Mut<Washed>>,
) {
    if let Some(mut washed) = washed {
        washed.remaining = WASHED_SECONDS;
        return;
    }
    // Un nombre entier, pour garder des pixels nets.
    let scale = (hitbox.radius / DROPS_BODY_RADIUS).round().max(1.0);
    let drops = commands
        .spawn((
            SpriteAnimation::new(&clips.drops),
            Transform::from_xyz(0.0, 0.0, DROPS_DEPTH).with_scale(Vec3::new(scale, scale, 1.0)),
            ChildOf(target),
        ))
        .id();
    commands.entity(target).insert(Washed {
        remaining: WASHED_SECONDS,
        drops,
    });
}

fn dry_washed_enemies(
    mut commands: Commands,
    time: Res<Time>,
    mut enemies: Query<(Entity, &mut Washed, &mut Health)>,
) {
    for (entity, mut washed, mut health) in &mut enemies {
        washed.remaining -= time.delta_secs();
        if washed.remaining <= 0.0 {
            set_washed_factor(&mut health, 1.0);
            commands.entity(washed.drops).despawn();
            commands.entity(entity).remove::<Washed>();
        }
    }
}

/// Change la fragilité sans signaler de changement de vie : les ennemis
/// grimacent dès que leur [`Health`] change, et ce n'est pas un coup.
pub(super) fn set_washed_factor(health: &mut Mut<Health>, factor: f32) {
    health.bypass_change_detection().set_washed_factor(factor);
}
