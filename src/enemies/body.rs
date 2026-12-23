//! Ce que partagent les ennemis à l'écran et en jeu : leurs animations de
//! base, leur corps, et les cercles qui annoncent leurs attaques au sol.

use bevy::prelude::*;

use super::{Enemy, emerging_body};
use crate::coins::CoinReward;
use crate::combat::{DeathClip, Health, Hitbox, HurtFlash, Stunned, Team};
use crate::faith::FaithReward;
use crate::player::PLAYER_BODY_HEIGHT;
use crate::sprites::{
    Clip, ClipLoader, ClipSet, GROUND_EFFECT_Z, OneShotEffect, Pivot, SHADOW_IMAGE, SheetSource,
    SpriteAnimation, one_shot_effect, sheet_source,
};

const EFFECT_SHEETS: SheetSource = sheet_source!("effets-ennemis", "fx-ennemis.json");
/// Un cercle porté par un ennemi passe sous les pieds, mais reste sur le sol :
/// la même profondeur que son ombre.
const CARRIED_RING_DEPTH: f32 = -0.5;

/// Les effets propres aux ennemis : cercles d'annonce, explosions, cris…
pub(super) fn load_effects(loader: &mut ClipLoader) -> ClipSet {
    loader.load(EFFECT_SHEETS, Pivot::Center)
}

/// Les animations qu'ont tous les ennemis.
pub(super) struct BodyClips {
    arrival: Clip,
    pub(super) idle: Clip,
    death: Clip,
    shadow: Handle<Image>,
}

impl BodyClips {
    /// Les prend dans `clips`, les planches de l'ennemi.
    pub(super) fn new(loader: &ClipLoader, clips: &ClipSet) -> Self {
        Self {
            arrival: clips.clip("apparition"),
            idle: clips.clip("idle"),
            death: clips.clip("mort"),
            shadow: loader.image(SHADOW_IMAGE),
        }
    }
}

/// Les réglages d'un type d'ennemi.
#[derive(Debug, Clone, Copy)]
pub(super) struct Traits {
    /// Points de vie.
    pub(super) health: f32,
    /// Foi gagnée par le moine à sa mort.
    pub(super) faith: u32,
    /// Deniers qu'il laisse tomber.
    pub(super) coins: u32,
    /// Rayon de sa hitbox.
    pub(super) radius: f32,
    /// Hauteur du centre du corps au-dessus des pieds, en pixels.
    pub(super) body_height: f32,
    /// Taille de l'ombre par rapport à celle du moine.
    pub(super) shadow_scale: f32,
}

impl Traits {
    /// Le corps d'un ennemi qui sort de terre à `position`.
    ///
    /// Blessé, il rougit au lieu de grimacer : ses gestes annoncent ses
    /// attaques, un coup reçu ne doit pas les cacher.
    pub(super) fn body(self, clips: &BodyClips, position: Vec2) -> impl Bundle {
        (
            Enemy,
            Team::Enemies,
            Hitbox {
                radius: self.radius,
            },
            Health::new(self.health),
            FaithReward(self.faith),
            CoinReward(self.coins),
            HurtFlash::default(),
            DeathClip(clips.death.clone()),
            emerging_body(
                &clips.arrival,
                &clips.shadow,
                position,
                self.body_height,
                self.shadow_scale,
            ),
        )
    }
}

/// Un cercle au sol qui annonce l'attaque de l'ennemi qui le porte.
#[derive(Component, Debug)]
pub(super) struct DangerRing;

/// Un cercle d'annonce qui se remplit en `seconds` secondes, à ajouter comme
/// enfant de l'ennemi : il disparaît avec lui.
pub(super) fn carried_ring(clip: &Clip, seconds: f32) -> impl Bundle + use<> {
    (
        DangerRing,
        OneShotEffect,
        SpriteAnimation::new(clip).lasting(seconds),
        // Sous les pieds du moine : c'est lui que le cercle prévient.
        Transform::from_xyz(0.0, -PLAYER_BODY_HEIGHT, CARRIED_RING_DEPTH),
    )
}

/// Un cercle d'annonce posé au sol, autour de `center`.
pub(super) fn ground_ring(clip: &Clip, center: Vec2, seconds: f32) -> impl Bundle + use<> {
    one_shot_effect(
        SpriteAnimation::new(clip).lasting(seconds),
        (center - Vec2::Y * PLAYER_BODY_HEIGHT).extend(GROUND_EFFECT_Z),
    )
}

/// Un ennemi étourdi n'attaque plus : son annonce s'efface.
pub(super) fn cancel_rings_of_stunned(
    mut commands: Commands,
    rings: Query<(Entity, &ChildOf), With<DangerRing>>,
    stunned: Query<(), With<Stunned>>,
) {
    for (ring, carrier) in &rings {
        if stunned.contains(carrier.parent()) {
            commands.entity(ring).despawn();
        }
    }
}

/// Joue `clip` en `seconds` secondes, sans le relancer s'il est en cours.
pub(super) fn play_lasting(animation: &mut SpriteAnimation, clip: &Clip, seconds: f32) {
    if !animation.is_playing(clip) {
        animation.restart_lasting(clip, seconds);
    }
}
