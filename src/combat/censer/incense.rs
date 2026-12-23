//! Encens : des nuages posés au sol, qui brûlent et ralentissent les ennemis
//! tant qu'ils sont dedans.
//!
//! Être dans plusieurs nuages à la fois ne fait pas plus mal.

use bevy::prelude::*;

use crate::combat::recovery::inflict;
use crate::combat::upgrades::Levels;
use crate::combat::{CombatSet, Health, HitRecovery, Hitbox, Team, WEAPON_EFFECTS};
use crate::run::RunScoped;
use crate::sprites::{Clip, ClipLoader, DepthSorted, Pivot, SpriteAnimation, one_shot_effect};

/// Durée de vie d'un nuage, en secondes, avant qu'il se dissipe, à chaque
/// niveau.
pub(in crate::combat) const CLOUD_LIFETIME: Levels<f32> = [2.0, 2.75, 3.5, 4.5];
/// Rayon d'un nuage, en pixels.
const CLOUD_RADIUS: f32 = 34.0;
/// Hauteur du centre du corps du moine au-dessus du sol, où flotte l'encens.
const BODY_HEIGHT: f32 = 45.0;
/// Le pixel de l'image d'un nuage posé sur sa position : au milieu, et assez
/// haut pour que le nuage traîne au ras du sol.
const CLOUD_PIVOT: Vec2 = Vec2::new(48.0, 6.0);
/// Temps passé dans l'encens entre deux brûlures, en secondes.
const BURN_INTERVAL: f32 = 0.5;
/// Points de vie retirés par une brûlure.
const BURN_DAMAGE: f32 = 1.0;
/// Vitesse d'un ennemi dans l'encens, par rapport à sa vitesse normale.
const SLOWDOWN: f32 = 0.5;

/// Fait vivre les nuages et brûler les ennemis qui les traversent.
pub(super) struct IncensePlugin;

impl Plugin for IncensePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<IncenseClips>().add_systems(
            Update,
            (
                burn_in_incense.in_set(CombatSet::ResolveHits),
                age_clouds.in_set(CombatSet::Cleanup),
            ),
        );
    }
}

/// Un nuage d'encens posé au sol.
#[derive(Component, Debug)]
#[require(RunScoped)]
pub(super) struct IncenseCloud {
    /// Temps restant avant qu'il se dissipe, en secondes.
    remaining: f32,
}

/// Un ennemi pris dans l'encens. Il en est débarrassé dès qu'il en sort.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Incensed {
    /// Temps restant avant la prochaine brûlure, en secondes.
    until_next_burn: f32,
}

impl Incensed {
    /// Par combien multiplier la vitesse d'un ennemi, selon qu'il est ou non
    /// dans l'encens.
    #[must_use]
    pub fn speed_factor(is_incensed: bool) -> f32 {
        if is_incensed { SLOWDOWN } else { 1.0 }
    }

    /// Avance vers la prochaine brûlure, et dit si elle a lieu à cette image.
    fn try_burn(&mut self, delta_secs: f32) -> bool {
        self.until_next_burn -= delta_secs;
        if self.until_next_burn > 0.0 {
            return false;
        }
        self.until_next_burn += BURN_INTERVAL;
        true
    }
}

/// Les trois âges d'un nuage, chargés une seule fois.
#[derive(Resource)]
pub(super) struct IncenseClips {
    arrival: Clip,
    drifting: Clip,
    fading: Clip,
}

impl FromWorld for IncenseClips {
    fn from_world(world: &mut World) -> Self {
        let clips = ClipLoader::new(world).load(WEAPON_EFFECTS, Pivot::Center);
        let cloud = |name| clips.clip(name).with_pivot(CLOUD_PIVOT);
        Self {
            arrival: cloud("encens-apparition"),
            drifting: cloud("encens-boucle"),
            fading: cloud("encens-dissipation"),
        }
    }
}

/// Un nouveau nuage à `position`, qui se dissipe après `lifetime` secondes.
///
/// Il n'a pas de [`Team`] : les tirs des ennemis le traversent.
pub(super) fn incense_cloud(clips: &IncenseClips, position: Vec2, lifetime: f32) -> impl Bundle {
    (
        IncenseCloud {
            remaining: lifetime,
        },
        Hitbox {
            radius: CLOUD_RADIUS,
        },
        SpriteAnimation::new(&clips.arrival),
        DepthSorted {
            body_height: BODY_HEIGHT,
        },
        Transform::from_translation(position.extend(0.0)),
    )
}

/// Fait vieillir les nuages : ils se forment, flottent, puis se dissipent.
fn age_clouds(
    mut commands: Commands,
    time: Res<Time>,
    clips: Res<IncenseClips>,
    mut clouds: Query<(Entity, &mut IncenseCloud, &mut SpriteAnimation, &Transform)>,
) {
    for (entity, mut cloud, mut animation, transform) in &mut clouds {
        cloud.remaining -= time.delta_secs();
        if cloud.remaining <= 0.0 {
            commands.entity(entity).despawn();
            commands.spawn(one_shot_effect(
                SpriteAnimation::new(&clips.fading),
                transform.translation,
            ));
        } else if animation.is_finished() {
            animation.play(&clips.drifting);
        }
    }
}

/// Brûle les ennemis qui sont dans un nuage, et repère ceux qui y entrent ou
/// en sortent.
fn burn_in_incense(
    mut commands: Commands,
    time: Res<Time>,
    clouds: Query<(&Transform, &Hitbox), With<IncenseCloud>>,
    mut targets: Query<
        (
            Entity,
            &Transform,
            &Hitbox,
            &Team,
            &mut Health,
            Option<&mut HitRecovery>,
            Option<&mut Incensed>,
        ),
        Without<IncenseCloud>,
    >,
) {
    for (entity, transform, hitbox, team, mut health, mut recovery, incensed) in &mut targets {
        if *team != Team::Enemies || health.is_dead() {
            continue;
        }
        let position = transform.translation.truncate();
        let is_inside = clouds.iter().any(|(cloud_transform, cloud_hitbox)| {
            cloud_hitbox.overlaps(cloud_transform.translation.truncate(), *hitbox, position)
        });
        match (is_inside, incensed) {
            (true, Some(mut incensed)) => {
                if incensed.try_burn(time.delta_secs()) {
                    inflict(&mut health, recovery.as_deref_mut(), BURN_DAMAGE);
                }
            }
            (true, None) => {
                commands.entity(entity).insert(Incensed {
                    until_next_burn: BURN_INTERVAL,
                });
            }
            (false, Some(_)) => {
                commands.entity(entity).remove::<Incensed>();
            }
            (false, None) => {}
        }
    }
}
