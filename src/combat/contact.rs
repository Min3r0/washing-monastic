//! Corps à corps : une entité avec [`ContactDamage`] blesse les entités du
//! camp adverse qu'elle touche (le fonceur qui atteint le moine).

use bevy::prelude::*;

use super::recovery::inflict;
use super::{CombatSet, Health, HitRecovery, Hitbox, MissalGuard, Stunned, Team};

/// Applique les dégâts des corps à corps.
pub(super) struct ContactPlugin;

impl Plugin for ContactPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, resolve_contact_hits.in_set(CombatSet::ResolveHits));
    }
}

/// Dégâts infligés à chaque contact avec une entité du camp adverse.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct ContactDamage {
    /// Points de vie retirés par contact.
    pub damage: f32,
}

/// Portée d'un coup au corps à corps au-delà de la hitbox, en pixels : les
/// ennemis s'arrêtent juste au bord du moine, ce petit surplus leur permet
/// de l'atteindre.
const CONTACT_REACH: f32 = 6.0;

fn resolve_contact_hits(
    attackers: Query<(&Transform, &Hitbox, &Team, &ContactDamage), Without<Stunned>>,
    mut targets: Query<(
        &Transform,
        &Hitbox,
        &Team,
        &mut Health,
        Option<&mut HitRecovery>,
        Option<&MissalGuard>,
    )>,
) {
    for (target_transform, target_hitbox, target_team, mut health, mut recovery, guard) in
        &mut targets
    {
        if health.is_dead() {
            continue;
        }
        let target_position = target_transform.translation.truncate();
        let hit = attackers.iter().find(|(transform, hitbox, team, _)| {
            let reach = Hitbox {
                radius: hitbox.radius + CONTACT_REACH,
            };
            let position = transform.translation.truncate();
            let is_blocked = guard.is_some_and(|guard| guard.covers(target_position, position));
            *team != target_team
                && !is_blocked
                && reach.overlaps(position, *target_hitbox, target_position)
        });
        // Un seul coup par image, même si plusieurs ennemis touchent la cible.
        if let Some((_, _, _, contact)) = hit {
            inflict(&mut health, recovery.as_deref_mut(), contact.damage);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat::order_combat_sets;

    const BODY: Hitbox = Hitbox { radius: 20.0 };

    fn test_app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).add_plugins(ContactPlugin);
        order_combat_sets(&mut app);
        app
    }

    fn spawn_attacker(app: &mut App, team: Team, position: Vec2) {
        app.world_mut().spawn((
            ContactDamage { damage: 1.0 },
            BODY,
            team,
            Transform::from_translation(position.extend(0.0)),
        ));
    }

    fn spawn_monk(app: &mut App) -> Entity {
        app.world_mut()
            .spawn((
                BODY,
                Team::Monk,
                Health::new(5.0),
                HitRecovery::new(1.0),
                Transform::default(),
            ))
            .id()
    }

    fn health_of(app: &App, entity: Entity) -> f32 {
        app.world()
            .get::<Health>(entity)
            .map_or(f32::NAN, Health::current)
    }

    #[test]
    fn an_enemy_at_the_edge_of_the_monk_hurts_him() {
        let mut app = test_app();
        let monk = spawn_monk(&mut app);
        // Juste au bord : les deux cercles se touchent sans se chevaucher.
        spawn_attacker(&mut app, Team::Enemies, Vec2::new(40.0, 0.0));

        app.update();

        assert!((health_of(&app, monk) - 4.0).abs() < 1e-6);
    }

    #[test]
    fn recovery_protects_from_the_next_frames() {
        let mut app = test_app();
        let monk = spawn_monk(&mut app);
        spawn_attacker(&mut app, Team::Enemies, Vec2::new(30.0, 0.0));
        spawn_attacker(&mut app, Team::Enemies, Vec2::new(-30.0, 0.0));

        app.update();
        app.update();

        assert!((health_of(&app, monk) - 4.0).abs() < 1e-6);
    }

    #[test]
    fn distant_enemies_do_not_hurt() {
        let mut app = test_app();
        let monk = spawn_monk(&mut app);
        spawn_attacker(&mut app, Team::Enemies, Vec2::new(100.0, 0.0));

        app.update();

        assert!((health_of(&app, monk) - 5.0).abs() < 1e-6);
    }

    #[test]
    fn allies_do_not_hurt() {
        let mut app = test_app();
        let monk = spawn_monk(&mut app);
        spawn_attacker(&mut app, Team::Monk, Vec2::new(30.0, 0.0));

        app.update();

        assert!((health_of(&app, monk) - 5.0).abs() < 1e-6);
    }
}
