//! Protection divine : une bulle de lumière arrête les prochains coups, puis
//! vole en éclats.
//!
//! C'est la vie du moine qui compte les coups arrêtés
//! ([`Health::raise_shield`]) ; ici, on ne fait que dessiner la bulle.

use bevy::prelude::*;

use super::{IN_FRONT_OF_MONK, PrayerClips, PrayerSet};
use crate::combat::Health;
use crate::player::Player;
use crate::sprites::{SpriteAnimation, one_shot_effect};

/// Montre la bulle tant que le moine est protégé.
pub(super) struct ProtectionPlugin;

impl Plugin for ProtectionPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (raise_bubbles, sustain_bubbles).chain().after(PrayerSet),
        );
    }
}

/// Nombre de coups arrêtés par une prière, avant la stat « Ferveur ».
pub(super) const SHIELD_HITS: u8 = 2;

/// La bulle autour du moine protégé.
#[derive(Component, Debug)]
pub(super) struct ShieldBubble;

fn raise_bubbles(
    mut commands: Commands,
    clips: Res<PrayerClips>,
    monks: Query<(Entity, &Health), (With<Player>, Changed<Health>)>,
    bubbles: Query<&ChildOf, With<ShieldBubble>>,
) {
    for (monk, health) in &monks {
        let has_bubble = bubbles.iter().any(|bubble| bubble.parent() == monk);
        if health.shield() > 0 && !has_bubble {
            commands.entity(monk).with_child((
                ShieldBubble,
                SpriteAnimation::new(&clips.shield_arrival),
                Transform::from_xyz(0.0, 0.0, IN_FRONT_OF_MONK),
            ));
        }
    }
}

/// Fait vivre les bulles formées, et éclater celles qui ont tout encaissé.
fn sustain_bubbles(
    mut commands: Commands,
    clips: Res<PrayerClips>,
    monks: Query<&Health, With<Player>>,
    mut bubbles: Query<(Entity, &ChildOf, &mut SpriteAnimation), With<ShieldBubble>>,
) {
    for (bubble, monk, mut animation) in &mut bubbles {
        let is_protected = monks
            .get(monk.parent())
            .is_ok_and(|health| health.shield() > 0);
        if !is_protected {
            commands.entity(bubble).despawn();
            commands.entity(monk.parent()).with_child(one_shot_effect(
                SpriteAnimation::new(&clips.shield_break),
                Vec3::Z * IN_FRONT_OF_MONK,
            ));
        } else if animation.is_finished() {
            animation.play(&clips.shield);
        }
    }
}
