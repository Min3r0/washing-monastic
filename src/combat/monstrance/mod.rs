//! Ostensoir : un rayon de lumière continu, de plus en plus fort.
//!
//! Tant que le joueur attaque, le moine lève l'ostensoir et un rayon part vers
//! la visée. Il s'arrête sur le premier ennemi ou le premier mur, et brûle
//! plus fort tant qu'il reste sur la même cible (voir [`focus`]).
//!
//! C'est le donjon qui connaît les murs : il appelle [`MonstranceBeam::block_at`].

use bevy::prelude::*;

use super::attack_speed::AttackClock;
use super::recovery::inflict;
use super::upgrades::Levels;
use super::{
    CombatSet, EquippedWeapon, Health, HitRecovery, Hitbox, Team, Upgrade, WeaponUpgrades,
};
use crate::controls::{AimIntent, ControlsSet, FireIntent};

mod display;
mod focus;
mod gesture;

use focus::Focus;
pub(super) use focus::{BLAZING_AFTER, KINDLING};
pub use gesture::MonstranceGesture;
#[cfg(test)]
pub(crate) use gesture::{LOWER_SECONDS, RAISE_SECONDS};

/// Fait lever l'ostensoir et briller son rayon.
pub(super) struct MonstrancePlugin;

impl Plugin for MonstrancePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(display::BeamDisplayPlugin).add_systems(
            Update,
            (
                aim_beams.in_set(CombatSet::Tick).after(ControlsSet),
                burn_with_beams.in_set(CombatSet::ResolveHits),
            ),
        );
    }
}

/// Longueur du rayon quand aucun mur ne l'arrête, en pixels : plus que la
/// plus grande salle.
const MAX_REACH: f32 = 2000.0;
/// Demi-largeur du rayon, en pixels.
const BEAM_HALF_WIDTH: f32 = 8.0;
/// Part de sa vitesse que garde le moine quand il brandit l'ostensoir, à
/// chaque niveau.
pub(super) const BEAM_PACE: Levels<f32> = [0.5, 0.6, 0.7, 0.85];

/// Permet à une entité (le moine) de lancer le rayon de l'ostensoir.
#[derive(Component, Debug)]
pub struct MonstranceBeam {
    gesture: Option<MonstranceGesture>,
    /// Vers où va le rayon (longueur 1).
    direction: Vec2,
    /// Où le rayon s'arrête, en pixels depuis le centre du moine.
    length: f32,
    focus: Focus,
    /// Part de sa vitesse que garde le moine quand il le brandit.
    pace: f32,
    /// De quel côté le moine est dessiné : à droite ou à gauche, de dos ou de face.
    faces_right: bool,
    faces_back: bool,
}

impl Default for MonstranceBeam {
    fn default() -> Self {
        Self {
            gesture: None,
            direction: Vec2::X,
            length: MAX_REACH,
            focus: Focus::default(),
            pace: BEAM_PACE[0],
            faces_right: true,
            faces_back: false,
        }
    }
}

impl MonstranceBeam {
    /// Le geste en cours, pour accorder l'animation du moine.
    #[must_use]
    pub fn gesture(&self) -> Option<MonstranceGesture> {
        self.gesture
    }

    /// Part de sa vitesse que garde le moine : il est ralenti quand il lève
    /// l'ostensoir ou le fait briller.
    #[must_use]
    pub fn pace(&self) -> f32 {
        match self.gesture {
            Some(MonstranceGesture::Raising(_) | MonstranceGesture::Shining(_)) => self.pace,
            Some(MonstranceGesture::Lowering(_)) | None => 1.0,
        }
    }

    /// Direction du rayon (longueur 1), ou `None` s'il ne brille pas.
    #[must_use]
    pub fn direction(&self) -> Option<Vec2> {
        self.is_shining().then_some(self.direction)
    }

    /// Arrête le rayon à `distance` pixels du moine, s'il allait plus loin.
    pub fn block_at(&mut self, distance: f32) {
        self.length = self.length.min(distance);
    }

    /// Accorde le départ du rayon au côté où le moine est dessiné.
    pub fn face(&mut self, right: bool, back: bool) {
        self.faces_right = right;
        self.faces_back = back;
    }

    fn is_shining(&self) -> bool {
        matches!(self.gesture, Some(MonstranceGesture::Shining(_)))
    }

    /// À quelle distance de `origin` le rayon touche un cercle posé en
    /// `target`, ou `None` s'il passe à côté ou s'arrête avant.
    fn distance_to(&self, origin: Vec2, target: Vec2, hitbox: Hitbox) -> Option<f32> {
        let offset = target - origin;
        let along = offset.dot(self.direction);
        let aside = offset.perp_dot(self.direction);
        let reach = hitbox.radius + BEAM_HALF_WIDTH;
        if along <= 0.0 || aside.abs() >= reach {
            return None;
        }
        let entry = (along - (reach * reach - aside * aside).sqrt()).max(0.0);
        (entry < self.length).then_some(entry)
    }
}

/// Lève ou baisse l'ostensoir, et tourne le rayon vers la visée.
fn aim_beams(
    clock: AttackClock,
    fire: Res<FireIntent>,
    aim: Res<AimIntent>,
    weapon: Res<EquippedWeapon>,
    upgrades: Res<WeaponUpgrades>,
    mut beams: Query<(&mut MonstranceBeam, &Transform, Option<&Health>)>,
) {
    for (mut beam, transform, health) in &mut beams {
        beam.length = MAX_REACH;
        beam.pace = upgrades.pick(Upgrade::BeamEase, &BEAM_PACE);
        if *weapon != EquippedWeapon::Monstrance || health.is_some_and(Health::is_dead) {
            beam.gesture = None;
            beam.focus = Focus::default();
            continue;
        }
        let aimed = aim.direction_from(transform.translation.truncate());
        beam.direction = aimed.unwrap_or(beam.direction);
        // Sans visée, il ne sait pas où envoyer le rayon : il ne commence pas.
        let wanted = fire.0 && (aimed.is_some() || beam.gesture.is_some());
        beam.gesture = gesture::next(beam.gesture, clock.delta_secs(), wanted);
    }
}

/// Arrête chaque rayon sur le premier ennemi qu'il rencontre, et le brûle.
fn burn_with_beams(
    clock: AttackClock,
    upgrades: Res<WeaponUpgrades>,
    mut beams: Query<(&mut MonstranceBeam, &Transform, &Team)>,
    mut targets: Query<
        (
            Entity,
            &Transform,
            &Hitbox,
            &Team,
            &mut Health,
            Option<&mut HitRecovery>,
        ),
        Without<MonstranceBeam>,
    >,
) {
    let kindling = upgrades.pick(Upgrade::BeamKindling, &KINDLING);
    for (mut beam, transform, team) in &mut beams {
        let origin = transform.translation.truncate();
        let nearest = targets
            .iter()
            .filter(|(_, _, _, target_team, health, _)| *target_team != team && !health.is_dead())
            .filter_map(|(target, target_transform, hitbox, ..)| {
                let position = target_transform.translation.truncate();
                let distance = beam.distance_to(origin, position, *hitbox)?;
                Some((target, distance))
            })
            .min_by(|(_, a), (_, b)| a.total_cmp(b))
            .filter(|_| beam.is_shining());
        if let Some((_, distance)) = nearest {
            beam.block_at(distance);
        }
        let target = nearest.map(|(target, _)| target);
        let damage = beam.focus.burn(target, clock.delta_secs(), kindling);
        if damage > 0.0
            && let Some((_, _, _, _, mut health, mut recovery)) =
                target.and_then(|target| targets.get_mut(target).ok())
        {
            inflict(&mut health, recovery.as_deref_mut(), damage);
        }
    }
}

#[cfg(test)]
mod tests;
