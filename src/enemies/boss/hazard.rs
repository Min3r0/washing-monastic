//! Danger annoncé : un coup en cercle qui tombera dans un instant, là où un
//! cercle se remplit au sol.

use bevy::prelude::*;

use super::Boss;
use crate::combat::{Blast, Team};
use crate::player::PLAYER_BODY_HEIGHT;
use crate::run::RunScoped;
use crate::sprites::{
    Clip, EFFECT_Z, GROUND_EFFECT_Z, OneShotEffect, SpriteAnimation, one_shot_effect,
};

/// Un coup à venir, centré sur l'entité.
#[derive(Component, Debug, Clone)]
#[require(RunScoped, Transform, Visibility)]
pub struct Hazard {
    /// Temps restant avant le coup, en secondes.
    left: f32,
    blast: Blast,
    /// L'image du coup, qui part `lead` secondes avant lui. `None` une fois
    /// qu'elle est partie.
    clip: Option<Clip>,
    lead: f32,
}

#[cfg(test)]
impl Hazard {
    /// Un coup sans image, pour les tests.
    pub(crate) fn for_tests() -> Self {
        Self {
            left: 1.0,
            blast: Blast {
                radius: 40.0,
                damage: 1.0,
            },
            clip: None,
            lead: 0.0,
        }
    }
}

/// Un coup `blast` en `position` dans `seconds` secondes, montré par `clip`.
/// `ring` est le cercle d'annonce. L'image du coup part `lead` secondes avant.
pub(super) fn hazard(
    (blast, position): (Blast, Vec2),
    seconds: f32,
    ring: &Clip,
    (clip, lead): (&Clip, f32),
) -> impl Bundle + use<> {
    (
        Hazard {
            left: seconds,
            blast,
            clip: Some(clip.clone()),
            lead,
        },
        Transform::from_translation(position.extend(0.0)),
        children![(
            OneShotEffect,
            SpriteAnimation::new(ring).lasting(seconds),
            // Sous les pieds du moine : c'est lui que le cercle prévient.
            Transform::from_xyz(0.0, -PLAYER_BODY_HEIGHT, GROUND_EFFECT_Z),
        )],
    )
}

/// Fait tomber les coups dont l'heure est venue. Ils s'effacent si le boss
/// est vaincu.
pub(super) fn trigger_hazards(
    mut commands: Commands,
    time: Res<Time>,
    bosses: Query<(), With<Boss>>,
    mut hazards: Query<(Entity, &mut Hazard, &Transform)>,
) {
    for (entity, mut hazard, transform) in &mut hazards {
        if bosses.is_empty() {
            commands.entity(entity).despawn();
            continue;
        }
        hazard.left -= time.delta_secs();
        let center = transform.translation.truncate();
        if hazard.left <= hazard.lead
            && let Some(clip) = hazard.clip.take()
        {
            commands.spawn(one_shot_effect(
                SpriteAnimation::new(&clip),
                (center - Vec2::Y * PLAYER_BODY_HEIGHT).extend(EFFECT_Z),
            ));
        }
        if hazard.left <= 0.0 {
            commands.spawn((hazard.blast, Team::Enemies, *transform));
            commands.entity(entity).despawn();
        }
    }
}
