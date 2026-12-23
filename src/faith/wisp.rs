//! Flammes de foi : un ennemi vaincu en laisse une, qui s'élève un instant
//! puis vole vers le moine. Il gagne la foi quand elle le rejoint.
//!
//! Rien à ramasser : la flamme trouve toujours le moine, même s'il est loin.

use bevy::prelude::*;

use super::{Faith, FaithReward, FaithSet};
use crate::combat::Health;
use crate::run::RunScoped;
use crate::sprites::{
    Clip, ClipLoader, EFFECT_Z, Pivot, SheetSource, SpriteAnimation, sheet_source,
};

/// Fait naître les flammes et les amène au moine.
pub(super) struct WispPlugin;

impl Plugin for WispPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WispClip>().add_systems(
            Update,
            (fly_wisps, release_wisps).chain().in_set(FaithSet::Gain),
        );
    }
}

/// Une flamme de foi en route vers le moine.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
#[require(RunScoped)]
pub struct FaithWisp {
    /// Foi que le moine gagne quand elle l'atteint.
    amount: u32,
    /// Temps écoulé depuis qu'elle a quitté l'ennemi, en secondes.
    age: f32,
}

/// Temps pendant lequel la flamme s'élève sur place, en secondes : on voit
/// d'où elle vient.
const RISE_SECONDS: f32 = 0.35;
/// Vitesse à laquelle elle s'élève, en pixels par seconde.
const RISE_SPEED: f32 = 70.0;
/// Accélération vers le moine, en pixels par seconde au carré : elle finit
/// toujours par le rattraper, même s'il s'enfuit.
const HOMING_ACCELERATION: f32 = 1600.0;
/// Le moine absorbe la flamme à cette distance de son centre, en pixels.
const ABSORB_DISTANCE: f32 = 16.0;

const SHEETS: SheetSource = sheet_source!("objets", "objets.json");

/// L'animation de la flamme.
#[derive(Resource)]
struct WispClip(Clip);

impl FromWorld for WispClip {
    fn from_world(world: &mut World) -> Self {
        let objects = ClipLoader::new(world).load(SHEETS, Pivot::Center);
        Self(objects.clip("foi"))
    }
}

/// Laisse une flamme à la place de chaque ennemi qui vient de tomber.
///
/// Il est retiré du jeu juste après, dans la même image : il n'est
/// récompensé qu'une fois.
fn release_wisps(
    mut commands: Commands,
    clip: Res<WispClip>,
    enemies: Query<(&Health, &FaithReward, &Transform)>,
) {
    for (health, reward, transform) in &enemies {
        if health.is_dead() {
            commands.spawn((
                FaithWisp {
                    amount: reward.0,
                    age: 0.0,
                },
                SpriteAnimation::new(&clip.0),
                Transform::from_translation(transform.translation.with_z(EFFECT_Z)),
            ));
        }
    }
}

/// Fait voler les flammes et donne leur foi au moine quand elles l'atteignent.
fn fly_wisps(
    mut commands: Commands,
    time: Res<Time>,
    mut wisps: Query<(Entity, &mut FaithWisp, &mut Transform)>,
    mut monks: Query<(&Transform, &mut Faith), Without<FaithWisp>>,
) {
    let Ok((monk, mut faith)) = monks.single_mut() else {
        return;
    };
    let target = monk.translation.truncate();
    let delta = time.delta_secs();
    for (entity, mut wisp, mut transform) in &mut wisps {
        wisp.age += delta;
        let homing_time = wisp.age - RISE_SECONDS;
        if homing_time <= 0.0 {
            transform.translation.y += RISE_SPEED * delta;
            continue;
        }
        let position = transform.translation.truncate();
        let max_step = HOMING_ACCELERATION * homing_time * delta;
        let next = position.move_towards(target, max_step);
        transform.translation = next.extend(transform.translation.z);
        if next.distance(target) <= ABSORB_DISTANCE {
            faith.gain(wisp.amount);
            commands.entity(entity).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;

    use super::*;
    use crate::combat::CombatPlugin;
    use crate::controls::{AimIntent, FireIntent, SwitchWeaponIntent};
    use crate::faith::FaithPlugin;
    use crate::sprites::init_sprite_assets;

    const REWARD: u32 = 10;

    /// Le combat et la foi, avec un moine immobile au centre.
    fn test_app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()));
        init_sprite_assets(&mut app);
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            50,
        )))
        .init_resource::<AimIntent>()
        .init_resource::<FireIntent>()
        .init_resource::<SwitchWeaponIntent>()
        .add_plugins((CombatPlugin, FaithPlugin));
        app.world_mut()
            .spawn((Faith::new(100), Transform::default()));
        app.update();
        app
    }

    fn spawn_enemy(app: &mut App, health: Health) {
        app.world_mut().spawn((
            health,
            FaithReward(REWARD),
            Transform::from_xyz(400.0, 0.0, 0.0),
        ));
    }

    fn dead() -> Health {
        let mut health = Health::new(1.0);
        health.take_damage(1.0);
        health
    }

    fn faith(app: &mut App) -> u32 {
        let world = app.world_mut();
        world
            .query::<&Faith>()
            .iter(world)
            .map(Faith::current)
            .sum()
    }

    fn wisp_count(app: &mut App) -> usize {
        let world = app.world_mut();
        world.query::<&FaithWisp>().iter(world).count()
    }

    #[test]
    fn a_fallen_enemy_releases_a_single_wisp() {
        let mut app = test_app();
        spawn_enemy(&mut app, dead());

        app.update();
        app.update();

        assert_eq!(wisp_count(&mut app), 1);
        assert_eq!(faith(&mut app), 0, "la flamme n'est pas encore arrivée");
    }

    #[test]
    fn the_monk_gains_faith_when_the_wisp_arrives() {
        let mut app = test_app();
        spawn_enemy(&mut app, dead());

        for _ in 0..40 {
            app.update();
        }

        assert_eq!(faith(&mut app), REWARD);
        assert_eq!(wisp_count(&mut app), 0);
    }

    #[test]
    fn a_living_enemy_gives_nothing() {
        let mut app = test_app();
        spawn_enemy(&mut app, Health::new(1.0));

        app.update();

        assert_eq!(wisp_count(&mut app), 0);
    }
}
