//! Bénédiction : pendant quelques secondes, tous les coups du moine font
//! plus mal, quelle que soit son arme. Un cercle de lumière le suit au sol.

use bevy::prelude::*;

use super::{PrayerClips, PrayerSet};
use crate::combat::{CombatSet, Health};
use crate::enemies::Enemy;
use crate::sprites::SpriteAnimation;

/// Fait durer la bénédiction et affaiblit les ennemis face au moine béni.
pub(super) struct BlessingPlugin;

impl Plugin for BlessingPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                (fade_blessings, weaken_enemies)
                    .chain()
                    .in_set(CombatSet::Tick),
                (light_blessed, dim_unblessed).after(PrayerSet),
            ),
        );
    }
}

/// Durée de la bénédiction avant la stat « Ferveur », en secondes.
const BLESSING_SECONDS: f32 = 10.0;
/// Par combien elle multiplie les dégâts du moine.
const BLESSING_POWER: f32 = 1.5;
/// Le cercle est au sol : sous les personnages, comme les ombres.
const HALO_DEPTH: f32 = -0.45;

/// Le moine est béni : ses coups font plus mal.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Blessing {
    /// Temps restant, en secondes.
    remaining: f32,
    /// Durée totale, en secondes.
    duration: f32,
}

/// Le cercle de lumière au pied du moine béni.
#[derive(Component, Debug)]
pub(super) struct BlessingHalo;

impl Blessing {
    /// Une bénédiction qui dure `power` fois sa durée de base.
    pub(super) fn new(power: f32) -> Self {
        let duration = BLESSING_SECONDS * power;
        Self {
            remaining: duration,
            duration,
        }
    }

    /// Part du temps restant, de 1 (elle commence) à 0.
    #[must_use]
    pub fn fraction(&self) -> f32 {
        (self.remaining / self.duration).clamp(0.0, 1.0)
    }
}

/// La bénédiction s'épuise avec le temps, et s'éteint si le moine tombe.
fn fade_blessings(
    mut commands: Commands,
    time: Res<Time>,
    mut blessings: Query<(Entity, &mut Blessing, &Health)>,
) {
    for (entity, mut blessing, health) in &mut blessings {
        blessing.remaining -= time.delta_secs();
        if blessing.remaining <= 0.0 || health.is_dead() {
            commands.entity(entity).remove::<Blessing>();
        }
    }
}

/// Règle la fragilité des ennemis selon que le moine est béni ou non.
fn weaken_enemies(
    blessings: Query<(), With<Blessing>>,
    mut enemies: Query<&mut Health, With<Enemy>>,
) {
    let fragility = if blessings.is_empty() {
        1.0
    } else {
        BLESSING_POWER
    };
    for mut health in &mut enemies {
        // Sans le signaler à Bevy : une vie « changée » veut dire « blessée »,
        // et l'ennemi jouerait son animation de douleur.
        health.bypass_change_detection().set_fragility(fragility);
    }
}

fn light_blessed(
    mut commands: Commands,
    clips: Res<PrayerClips>,
    monks: Query<Entity, Added<Blessing>>,
) {
    for monk in &monks {
        commands.entity(monk).with_child((
            BlessingHalo,
            SpriteAnimation::new(&clips.blessing),
            Transform::from_xyz(0.0, 0.0, HALO_DEPTH),
        ));
    }
}

fn dim_unblessed(
    mut commands: Commands,
    blessed: Query<(), With<Blessing>>,
    halos: Query<(Entity, &ChildOf), With<BlessingHalo>>,
) {
    for (halo, monk) in &halos {
        if !blessed.contains(monk.parent()) {
            commands.entity(halo).despawn();
        }
    }
}
