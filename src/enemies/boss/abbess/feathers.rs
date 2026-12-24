//! Les plumes de l'Abbesse : en spirale, ou en cercle quand elle réapparaît.

use bevy::prelude::*;

use super::{Abbess, AbbessAssets, Spell};
use crate::combat::{Hitbox, ImpactClip, Projectile, Team};
use crate::enemies::boss::routine::{Phase, Step, ring_directions};
use crate::enemies::steering::Awake;
use crate::sprites::{PROJECTILE_Z, SpriteAnimation};

/// Vitesse d'une plume, en pixels par seconde.
const SPEED: f32 = 240.0;
/// Durée de vol d'une plume, en secondes : assez pour traverser la salle.
const LIFETIME: f32 = 5.0;
/// Points de vie retirés au moine par une plume.
const DAMAGE: f32 = 1.0;
/// Rayon de la hitbox d'une plume.
const RADIUS: f32 = 8.0;
/// Les plumes partent du bord de l'Abbesse.
const SPAWN_OFFSET: f32 = 40.0;

/// Nombre de branches de la spirale, calme puis énervée.
const SPIRAL_ARMS: (u16, u16) = (3, 4);
/// Temps entre deux plumes d'une même branche, en secondes.
const SPIRAL_INTERVAL: f32 = 0.15;
/// Angle dont tourne la spirale entre deux plumes, en radians.
const SPIRAL_TURN: f32 = 0.24;
/// Nombre de plumes du cercle, calme puis énervée.
const BURST_COUNT: (u16, u16) = (10, 16);

/// Où en est une spirale.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(super) struct Spiral {
    /// Direction de la prochaine plume de la première branche, en radians.
    angle: f32,
    /// Temps avant la prochaine salve, en secondes.
    wait: f32,
}

impl Spiral {
    /// Une spirale dont les premières plumes encadrent `aim` : la première
    /// salve ne vise pas le moine.
    pub(super) fn towards(aim: Vec2) -> Self {
        Self {
            angle: aim.to_angle() + SPIRAL_TURN * 2.0,
            wait: 0.0,
        }
    }

    /// Fait avancer le temps et renvoie l'angle de la salve qui part, s'il y
    /// en a une.
    fn tick(&mut self, delta: f32) -> Option<f32> {
        self.wait -= delta;
        if self.wait > 0.0 {
            return None;
        }
        self.wait += SPIRAL_INTERVAL;
        let angle = self.angle;
        self.angle += SPIRAL_TURN;
        Some(angle)
    }
}

/// Tire les plumes des spirales en cours.
pub(super) fn shoot_spirals(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<AbbessAssets>,
    mut abbesses: Query<(&mut Abbess, &Transform), Awake<Abbess>>,
) {
    for (mut abbess, transform) in &mut abbesses {
        if abbess.routine.step() != Step::Striking(Spell::Spiral) {
            continue;
        }
        let Some(angle) = abbess.spiral.tick(time.delta_secs()) else {
            continue;
        };
        let origin = transform.translation.truncate();
        let arms = abbess.routine.phase().pick(SPIRAL_ARMS.0, SPIRAL_ARMS.1);
        for direction in ring_directions(arms) {
            let direction = Vec2::from_angle(angle).rotate(direction);
            commands.spawn(feather(&assets, origin, direction));
        }
    }
}

/// Un cercle de plumes autour de `origin`.
pub(super) fn burst(commands: &mut Commands, assets: &AbbessAssets, origin: Vec2, phase: Phase) {
    for direction in ring_directions(phase.pick(BURST_COUNT.0, BURST_COUNT.1)) {
        commands.spawn(feather(assets, origin, direction));
    }
}

fn feather(assets: &AbbessAssets, origin: Vec2, direction: Vec2) -> impl Bundle + use<> {
    (
        Projectile {
            velocity: direction * SPEED,
            remaining_lifetime: LIFETIME,
            damage: DAMAGE,
        },
        Team::Enemies,
        Hitbox { radius: RADIUS },
        SpriteAnimation::new(&assets.feather),
        ImpactClip(assets.feather_impact.clone()),
        Transform::from_translation((origin + direction * SPAWN_OFFSET).extend(PROJECTILE_Z))
            .with_rotation(Quat::from_rotation_z(direction.to_angle())),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_spiral_turns_a_little_with_each_volley() {
        let mut spiral = Spiral::towards(Vec2::X);
        let first = spiral.tick(0.01);
        assert!(first.is_some_and(|angle| angle.abs() > 0.1), "{first:?}");
        assert_eq!(spiral.tick(0.01), None);
        let second = spiral.tick(SPIRAL_INTERVAL);
        let turn = first.zip(second).map_or(f32::NAN, |(a, b)| b - a);
        assert!((turn - SPIRAL_TURN).abs() < 1e-5);
    }
}
