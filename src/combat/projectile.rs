//! Projectiles : avancent en ligne droite puis disparaissent au bout d'un moment.

use bevy::prelude::*;

use super::CombatSet;
use crate::run::RunScoped;
use crate::sprites::{Clip, EFFECT_Z, SpriteAnimation, one_shot_effect};

/// Fait avancer les projectiles et supprime ceux qui ont fini leur course.
pub(super) struct ProjectilePlugin;

impl Plugin for ProjectilePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                move_projectiles.in_set(CombatSet::MoveProjectiles),
                despawn_expired_projectiles.in_set(CombatSet::Cleanup),
            ),
        );
    }
}

/// Un objet lancé qui avance tout droit.
///
/// Pour savoir qui il peut toucher, on lui ajoute aussi une [`Team`](super::Team)
/// et une [`Hitbox`](super::Hitbox).
#[derive(Component, Debug, Clone, Copy, PartialEq)]
#[require(RunScoped)]
pub struct Projectile {
    /// Vitesse et direction, en pixels par seconde.
    pub velocity: Vec2,
    /// Temps restant avant de disparaître, en secondes.
    pub remaining_lifetime: f32,
    /// Points de vie retirés à ce qu'il touche.
    pub damage: f32,
}

/// L'éclat d'un projectile, joué là où il finit sa course.
#[derive(Component, Debug, Clone)]
pub struct ImpactClip(pub Clip);

impl Projectile {
    /// Vrai quand le projectile a fini sa course (temps écoulé ou cible touchée).
    #[must_use]
    pub fn is_spent(&self) -> bool {
        self.remaining_lifetime <= 0.0
    }

    /// Arrête le projectile : il disparaîtra à la fin de l'image.
    pub fn spend(&mut self) {
        self.remaining_lifetime = 0.0;
    }
}

fn move_projectiles(time: Res<Time>, mut projectiles: Query<(&mut Transform, &mut Projectile)>) {
    let delta = time.delta_secs();
    for (mut transform, mut projectile) in &mut projectiles {
        transform.translation += (projectile.velocity * delta).extend(0.0);
        projectile.remaining_lifetime -= delta;
    }
}

fn despawn_expired_projectiles(
    mut commands: Commands,
    projectiles: Query<(
        Entity,
        &Projectile,
        &Transform,
        Option<&ImpactClip>,
        Option<&SpriteAnimation>,
    )>,
) {
    for (entity, projectile, transform, impact, animation) in &projectiles {
        if !projectile.is_spent() {
            continue;
        }
        commands.entity(entity).despawn();
        if let Some(ImpactClip(clip)) = impact {
            // Du même côté que le projectile, s'il était retourné.
            let mirrored = animation.is_some_and(SpriteAnimation::is_mirrored);
            commands.spawn(one_shot_effect(
                SpriteAnimation::new(clip).mirrored(mirrored),
                transform.translation.with_z(EFFECT_Z),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sprites::OneShotEffect;

    #[test]
    fn a_spent_projectile_leaves_its_impact_where_it_stopped() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, ProjectilePlugin));
        let spent = Projectile {
            velocity: Vec2::ZERO,
            remaining_lifetime: 0.0,
            damage: 1.0,
        };
        let place = Transform::from_xyz(30.0, 40.0, 0.0);
        app.world_mut()
            .spawn((spent, ImpactClip(Clip::default()), place));

        app.update();

        let world = app.world_mut();
        let impacts: Vec<Vec2> = world
            .query_filtered::<&Transform, With<OneShotEffect>>()
            .iter(world)
            .map(|transform| transform.translation.truncate())
            .collect();
        assert_eq!(impacts, vec![Vec2::new(30.0, 40.0)]);
        assert_eq!(world.query::<&Projectile>().iter(world).count(), 0);
    }
}
