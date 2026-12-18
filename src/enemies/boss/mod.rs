//! Boss de l'étage : le Prieur maudit.
//!
//! Un gros octogone qui enchaîne trois attaques dans un ordre fixe (voir
//! [`brain`]) : une salve en éventail vers le moine, un cercle de maléfices,
//! puis une charge annoncée (il blanchit avant de foncer). Entre deux
//! attaques, il se rapproche lentement.
//!
//! À mi-vie, il s'énerve : il devient orange, attaque plus vite, tire plus
//! de maléfices et appelle deux fonceurs à l'aide.

use bevy::prelude::*;

use super::charger::{ChargerAssets, spawn_charger};
use super::{Enemy, player_position};
use crate::combat::{ContactDamage, Health, Hitbox, Team};
use crate::player::Player;

mod brain;
mod health_bar;
mod volleys;

use brain::{Action, Brain, Order, Phase};
use volleys::{CURSE_RADIUS, CurseLook, fire_volley};

pub use health_bar::{BossHealthBar, BossHealthBarFill};

/// Prépare l'apparence du boss et le fait agir.
pub(super) struct BossPlugin;

impl Plugin for BossPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load_boss_assets).add_systems(
            Update,
            (
                (run_boss_brain, move_boss, enrage_boss, tint_boss).chain(),
                (
                    health_bar::spawn_boss_health_bar,
                    health_bar::update_boss_health_bar,
                    health_bar::remove_boss_health_bar,
                ),
            ),
        );
    }
}

/// Le boss et son cerveau.
#[derive(Component, Debug, Default)]
pub struct Boss {
    brain: Brain,
    /// Direction de la charge, choisie au début de la préparation : le
    /// joueur qui s'écarte à temps l'esquive.
    charge_direction: Vec2,
}

/// Nom affiché au-dessus de la barre de vie du boss (sans accent : la
/// police par défaut n'en a pas).
const BOSS_NAME: &str = "Le Prieur maudit";
/// Points de vie : une quarantaine d'hosties.
const BOSS_HEALTH: f32 = 40.0;
/// Sous cette part de sa vie, le boss passe en seconde phase.
const ENRAGE_THRESHOLD: f32 = 0.5;
/// Rayon de l'octogone qui représente le boss (et de sa hitbox).
const BOSS_RADIUS: f32 = 44.0;
/// Points de vie retirés au moine au contact.
const BOSS_CONTACT_DAMAGE: f32 = 1.0;
/// Vitesse quand il se rapproche entre deux attaques (le moine va à 300).
const DRIFT_SPEED: f32 = 80.0;
/// Il ne se rapproche pas plus près que cette distance du moine.
const DRIFT_STOP_DISTANCE: f32 = 160.0;
/// Vitesse de la charge, en pixels par seconde.
const CHARGE_SPEED: f32 = 700.0;
/// Distance d'apparition des deux fonceurs appelés à mi-vie, de chaque côté.
const SUMMON_OFFSET: f32 = 110.0;

/// Bronze terni du boss au calme.
const CALM_COLOR: Color = Color::srgb(0.62, 0.46, 0.16);
/// Orange ardent du boss énervé.
const ENRAGED_COLOR: Color = Color::srgb(0.9, 0.32, 0.1);
/// Blanc d'avertissement pendant qu'il se prépare à charger.
const WIND_UP_COLOR: Color = Color::srgb(0.96, 0.95, 0.88);
/// Or vif des maléfices du boss (différents de ceux du tireur).
const CURSE_COLOR: Color = Color::srgb(0.98, 0.7, 0.2);

/// Formes et couleurs du boss et de ses maléfices.
#[derive(Resource)]
pub(super) struct BossAssets {
    mesh: Handle<Mesh>,
    calm: Handle<ColorMaterial>,
    enraged: Handle<ColorMaterial>,
    wind_up: Handle<ColorMaterial>,
    curse: CurseLook,
}

impl BossAssets {
    /// La couleur qui correspond à ce que fait le boss.
    fn material_for(&self, phase: Phase, action: Action) -> &Handle<ColorMaterial> {
        match (action, phase) {
            (Action::WindingUp, _) => &self.wind_up,
            (_, Phase::Calm) => &self.calm,
            (_, Phase::Enraged) => &self.enraged,
        }
    }
}

fn load_boss_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.insert_resource(BossAssets {
        mesh: meshes.add(RegularPolygon::new(BOSS_RADIUS, 8)),
        calm: materials.add(CALM_COLOR),
        enraged: materials.add(ENRAGED_COLOR),
        wind_up: materials.add(WIND_UP_COLOR),
        curse: CurseLook {
            mesh: meshes.add(Circle::new(CURSE_RADIUS)),
            material: materials.add(CURSE_COLOR),
        },
    });
}

/// Fait apparaître le boss à `position`.
pub(super) fn spawn_boss(commands: &mut Commands, assets: &BossAssets, position: Vec2) {
    commands.spawn((
        Enemy,
        Boss::default(),
        Team::Enemies,
        Hitbox {
            radius: BOSS_RADIUS,
        },
        Health::new(BOSS_HEALTH),
        ContactDamage {
            damage: BOSS_CONTACT_DAMAGE,
        },
        Mesh2d(assets.mesh.clone()),
        MeshMaterial2d(assets.calm.clone()),
        Transform::from_translation(position.extend(0.0)),
    ));
}

/// Fait réfléchir le boss et exécute ses ordres : tirer ou viser.
fn run_boss_brain(
    mut commands: Commands,
    time: Res<Time>,
    assets: Option<Res<BossAssets>>,
    players: Query<&Transform, (With<Player>, Without<Enemy>)>,
    mut bosses: Query<(&mut Boss, &Transform)>,
) {
    let (Some(assets), Some(target)) = (assets, player_position(&players)) else {
        return;
    };
    for (mut boss, transform) in &mut bosses {
        let origin = transform.translation.truncate();
        match boss.brain.tick(time.delta_secs()) {
            Some(Order::Volley(attack)) => {
                let phase = boss.brain.phase();
                fire_volley(&mut commands, &assets.curse, attack, phase, origin, target);
            }
            Some(Order::WindUp) => {
                boss.charge_direction = (target - origin).try_normalize().unwrap_or(Vec2::NEG_Y);
            }
            // La direction a déjà été choisie pendant la préparation.
            Some(Order::Charge) | None => {}
        }
    }
}

/// Déplace le boss selon ce qu'il fait : il approche, attend ou fonce.
fn move_boss(
    time: Res<Time>,
    players: Query<&Transform, (With<Player>, Without<Enemy>)>,
    mut bosses: Query<(&Boss, &mut Transform), Without<Player>>,
) {
    let target = player_position(&players);
    let delta = time.delta_secs();
    for (boss, mut transform) in &mut bosses {
        let position = transform.translation.truncate();
        let step = match (boss.brain.action(), target) {
            (Action::Resting, Some(target)) => drift_step(position, target, DRIFT_SPEED * delta),
            (Action::Charging, _) => boss.charge_direction * CHARGE_SPEED * delta,
            (Action::Resting, None) | (Action::WindingUp, _) => Vec2::ZERO,
        };
        if step != Vec2::ZERO {
            transform.translation += step.extend(0.0);
        }
    }
}

/// Pas vers `target`, sans dépasser `max_step` et sans s'approcher à moins
/// de [`DRIFT_STOP_DISTANCE`].
fn drift_step(position: Vec2, target: Vec2, max_step: f32) -> Vec2 {
    let offset = target - position;
    let room_left = (offset.length() - DRIFT_STOP_DISTANCE).max(0.0);
    offset.normalize_or_zero() * max_step.min(room_left)
}

/// Passe le boss en seconde phase à mi-vie, et appelle deux fonceurs.
fn enrage_boss(
    mut commands: Commands,
    charger_assets: Option<Res<ChargerAssets>>,
    mut bosses: Query<(&mut Boss, &Health, &Transform), Changed<Health>>,
) {
    for (mut boss, health, transform) in &mut bosses {
        if health.is_dead() || health.fraction() > ENRAGE_THRESHOLD || !boss.brain.enrage() {
            continue;
        }
        info!("Le boss s'énerve !");
        let Some(charger_assets) = &charger_assets else {
            continue;
        };
        let origin = transform.translation.truncate();
        for side in [Vec2::X, Vec2::NEG_X] {
            spawn_charger(&mut commands, charger_assets, origin + side * SUMMON_OFFSET);
        }
    }
}

/// Change la couleur du boss selon sa phase et ce qu'il fait.
fn tint_boss(
    assets: Option<Res<BossAssets>>,
    mut bosses: Query<(&Boss, &mut MeshMaterial2d<ColorMaterial>)>,
) {
    let Some(assets) = assets else {
        return;
    };
    for (boss, mut material) in &mut bosses {
        let wanted = assets.material_for(boss.brain.phase(), boss.brain.action());
        // On ne touche au matériau que s'il change : Bevy repère les changements.
        if material.0 != *wanted {
            material.0 = wanted.clone();
        }
    }
}

#[cfg(test)]
mod tests;
