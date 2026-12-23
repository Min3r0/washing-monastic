//! Coups critiques : le mot « Critique ! » s'élève de l'ennemi touché, pour
//! que le joueur voie son coup de chance.

use bevy::prelude::*;

use super::{CombatSet, Health};
use crate::run::RunScoped;
use crate::sprites::EFFECT_Z;

/// Montre les coups critiques.
pub(super) struct CriticalPlugin;

impl Plugin for CriticalPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (raise_labels, show_critical_strikes)
                .chain()
                // Avant le retrait des morts : le coup fatal se voit aussi.
                .after(CombatSet::ResolveHits)
                .before(CombatSet::Cleanup),
        );
    }
}

/// Le mot qui s'élève au-dessus d'un ennemi.
#[derive(Component, Debug)]
#[require(RunScoped)]
pub struct CriticalLabel {
    /// Temps restant avant qu'il disparaisse, en secondes.
    remaining: f32,
}

const LABEL_SECONDS: f32 = 0.6;
/// Vitesse à laquelle le mot s'élève, en pixels par seconde.
const RISE_SPEED: f32 = 60.0;
/// Hauteur de départ au-dessus du centre de l'ennemi, en pixels.
const LABEL_HEIGHT: f32 = 50.0;
const FONT_SIZE: f32 = 20.0;
const GOLD: Color = Color::srgb(1.0, 0.85, 0.35);

fn show_critical_strikes(mut commands: Commands, mut targets: Query<(&mut Health, &Transform)>) {
    for (mut health, transform) in &mut targets {
        // Sans le signaler à Bevy : ce n'est pas une nouvelle blessure.
        if !health.bypass_change_detection().take_critical_strike() {
            continue;
        }
        let position = transform.translation.truncate() + Vec2::Y * LABEL_HEIGHT;
        commands.spawn((
            CriticalLabel {
                remaining: LABEL_SECONDS,
            },
            Text2d::new("Critique !"),
            TextFont::from_font_size(FONT_SIZE),
            TextColor(GOLD),
            Transform::from_translation(position.extend(EFFECT_Z)),
        ));
    }
}

fn raise_labels(
    mut commands: Commands,
    time: Res<Time>,
    mut labels: Query<(Entity, &mut CriticalLabel, &mut Transform)>,
) {
    for (entity, mut label, mut transform) in &mut labels {
        label.remaining -= time.delta_secs();
        transform.translation.y += RISE_SPEED * time.delta_secs();
        if label.remaining <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}
