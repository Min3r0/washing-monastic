//! Encensoir : l'arme de mêlée du moine.
//!
//! Tant que le joueur attaque, l'encensoir tourne autour du moine au bout de
//! sa chaîne. Il frappe chaque ennemi à portée une fois par tour, au moment
//! où il passe sur lui, et sème des nuages d'encens (voir [`incense`]).

use bevy::prelude::*;

use super::attack_speed::AttackClock;
use super::recovery::inflict;
use super::upgrades::Levels;
use super::{
    CombatSet, EquippedWeapon, Health, HitRecovery, Hitbox, Team, Upgrade, WeaponUpgrades,
};
use crate::controls::{ControlsSet, FireIntent};

mod incense;
mod orbit;

pub(super) use incense::CLOUD_LIFETIME;
pub use incense::Incensed;
use incense::{IncenseClips, incense_cloud};
use orbit::Orbit;

/// Fait tourner l'encensoir et vivre les nuages d'encens.
pub(super) struct CenserPlugin;

impl Plugin for CenserPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(incense::IncensePlugin).add_systems(
            Update,
            (
                turn_censers.in_set(CombatSet::Tick).after(ControlsSet),
                hit_with_censers.in_set(CombatSet::ResolveHits),
                drop_incense.in_set(CombatSet::ResolveHits),
            ),
        );
    }
}

/// Permet à une entité (le moine) de faire tourner un encensoir.
#[derive(Component, Debug, Default)]
pub struct CenserSwing {
    /// Où en est le tour, de 0 à 1.
    turn: f32,
    /// Part de tour faite à cette image (0 : l'encensoir ne tourne pas).
    step: f32,
    /// Temps restant avant le prochain nuage, en secondes.
    until_next_cloud: f32,
    orbit: Orbit,
}

/// Durée d'un tour, en secondes : celle de l'animation du moine.
pub(crate) const TURN_SECONDS: f32 = 0.66;
/// Points de vie retirés par l'encensoir à chaque passage, à chaque niveau.
pub(super) const CENSER_DAMAGE: Levels<f32> = [2.0, 2.5, 3.0, 4.0];
/// Longueur de la chaîne, en pixels : tout ce qui est plus près est touché.
const CENSER_REACH: f32 = 80.0;
/// Temps entre deux nuages, en secondes. Ce n'est pas une fraction simple du
/// tour : les nuages tombent à des endroits différents d'un tour à l'autre.
const CLOUD_INTERVAL: f32 = 0.25;
/// Distance au moine où tombent les nuages, en pixels.
const CLOUD_DISTANCE: f32 = 60.0;

impl CenserSwing {
    /// Temps passé dans le tour en cours, en secondes, ou `None` si
    /// l'encensoir ne tourne pas.
    #[must_use]
    pub fn turn_elapsed(&self) -> Option<f32> {
        self.is_turning().then_some(self.turn * TURN_SECONDS)
    }

    /// Accorde l'orbite au côté où le moine est dessiné : à droite ou à
    /// gauche, de dos ou de face.
    pub fn face(&mut self, right: bool, back: bool) {
        self.orbit = Orbit::seen_from(right, back);
    }

    fn is_turning(&self) -> bool {
        self.step > 0.0
    }

    /// Continue le tour pendant `delta_secs` secondes.
    fn advance(&mut self, delta_secs: f32) {
        self.step = delta_secs / TURN_SECONDS;
        self.turn = (self.turn + self.step).fract();
        self.until_next_cloud -= delta_secs;
    }

    /// S'arrête là où il en est : relancer l'encensoir ne fait gagner ni
    /// coup ni nuage.
    fn rest(&mut self) {
        self.step = 0.0;
    }

    /// Dit si un nuage tombe à cette image, et prépare le suivant.
    fn try_drop_cloud(&mut self) -> bool {
        if !self.is_turning() || self.until_next_cloud > 0.0 {
            return false;
        }
        self.until_next_cloud += CLOUD_INTERVAL;
        true
    }

    /// Vrai si l'encensoir, tenu en `center`, est passé sur `target` à cette image.
    fn sweeps(&self, center: Vec2, target: Vec2, target_hitbox: Hitbox) -> bool {
        let offset = target - center;
        self.is_turning()
            && offset.length() < CENSER_REACH + target_hitbox.radius
            && (self.turn - self.orbit.turn_towards(offset)).rem_euclid(1.0) < self.step
    }
}

fn turn_censers(
    clock: AttackClock,
    fire: Res<FireIntent>,
    weapon: Res<EquippedWeapon>,
    mut censers: Query<(&mut CenserSwing, Option<&Health>)>,
) {
    let wanted = fire.0 && *weapon == EquippedWeapon::Censer;
    for (mut censer, health) in &mut censers {
        // Un moine tombé lâche son encensoir.
        if wanted && !health.is_some_and(Health::is_dead) {
            censer.advance(clock.delta_secs());
        } else {
            censer.rest();
        }
    }
}

fn hit_with_censers(
    upgrades: Res<WeaponUpgrades>,
    censers: Query<(&CenserSwing, &Transform, &Team)>,
    mut targets: Query<
        (
            &Transform,
            &Hitbox,
            &Team,
            &mut Health,
            Option<&mut HitRecovery>,
        ),
        Without<CenserSwing>,
    >,
) {
    let damage = upgrades.pick(Upgrade::CenserWeight, &CENSER_DAMAGE);
    for (censer, transform, team) in &censers {
        let center = transform.translation.truncate();
        for (target_transform, hitbox, target_team, mut health, mut recovery) in &mut targets {
            let target = target_transform.translation.truncate();
            if target_team == team || health.is_dead() || !censer.sweeps(center, target, *hitbox) {
                continue;
            }
            inflict(&mut health, recovery.as_deref_mut(), damage);
        }
    }
}

fn drop_incense(
    mut commands: Commands,
    clips: Res<IncenseClips>,
    upgrades: Res<WeaponUpgrades>,
    mut censers: Query<(&mut CenserSwing, &Transform)>,
) {
    let lifetime = upgrades.pick(Upgrade::CenserIncense, &CLOUD_LIFETIME);
    for (mut censer, transform) in &mut censers {
        if censer.try_drop_cloud() {
            let offset = censer.orbit.direction(censer.turn) * CLOUD_DISTANCE;
            let position = transform.translation.truncate() + offset;
            commands.spawn(incense_cloud(&clips, position, lifetime));
        }
    }
}

#[cfg(test)]
mod tests;
