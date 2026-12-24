//! L'Abbesse aux corbeaux : une abbesse déchue aux ailes noires.
//!
//! Rapide, elle garde ses distances. Elle enchaîne toujours ses
//! attaques dans le même ordre :
//!
//! 1. **spirale** : ses plumes partent en tournant, il faut tourner avec ;
//! 2. **envol** : elle se disperse, intouchable, puis réapparaît de l'autre
//!    côté du moine, là où un sceau brille, dans un cercle de plumes ;
//! 3. **nuée** : des corbeaux se posent autour d'elle, puis fondent un à un
//!    sur le moine ;
//! 4. **envol**, encore.
//!
//! À mi-vie, elle s'énerve : pauses plus courtes, plus de plumes et plus de
//! corbeaux.

use bevy::prelude::*;

use super::routine::{Attack, Phase, Routine, Step};
use super::{Boss, has_lost_half};
use crate::combat::{ContactDamage, Health, Team};
use crate::enemies::ArrivalSeal;
use crate::enemies::body::Traits;
use crate::enemies::steering::{Awake, Surroundings, keep_distance};
use crate::obstacles::Flying;
use crate::sprites::{GROUND_EFFECT_Z, OneShotEffect, SpriteAnimation};

mod crows;
mod feathers;
mod look;

pub(super) use look::AbbessAssets;

/// Prépare l'apparence de l'Abbesse et la fait agir.
pub(super) struct AbbessPlugin;

impl Plugin for AbbessPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AbbessAssets>().add_systems(
            Update,
            (
                (
                    enrage_abbesses,
                    run_abbesses,
                    feathers::shoot_spirals,
                    return_from_flight,
                    float_abbesses,
                    look::animate_abbesses,
                )
                    .chain(),
                crows::launch_crows,
            ),
        );
    }
}

/// L'Abbesse et l'enchaînement de ses attaques.
#[derive(Component, Debug, Clone, Copy, Default)]
pub(super) struct Abbess {
    routine: Routine<Spell>,
    spiral: feathers::Spiral,
    /// Vrai entre la fin de son envol et le cercle de plumes de son retour.
    is_landing: bool,
}

/// Les attaques de l'Abbesse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Spell {
    /// Des plumes en spirale.
    Spiral,
    /// Elle disparaît et revient ailleurs.
    Flight,
    /// Des corbeaux fondent sur le moine.
    Crows,
}

impl Attack for Spell {
    const CYCLE: &'static [Self] = &[Self::Spiral, Self::Flight, Self::Crows, Self::Flight];

    fn preparation(self, phase: Phase) -> f32 {
        match self {
            Self::Spiral => phase.pick(0.65, 0.5),
            Self::Flight => 0.45,
            Self::Crows => phase.pick(0.55, 0.45),
        }
    }

    fn strike(self, phase: Phase) -> f32 {
        match self {
            Self::Spiral => phase.pick(1.8, 2.4),
            Self::Flight => ABSENCE_SECONDS + RETURN_SECONDS,
            Self::Crows => 0.55,
        }
    }

    fn rest(phase: Phase) -> f32 {
        phase.pick(1.3, 0.75)
    }
}

/// Nom affiché au-dessus de sa barre de vie.
const BOSS_NAME: &str = "L'Abbesse aux corbeaux";
const TRAITS: Traits = Traits {
    health: 44.0,
    faith: 50,
    coins: 20,
    radius: 32.0,
    body_height: 78.0,
    shadow_scale: 1.7,
};
/// Hauteur du centre du corps au-dessus du sol, en pixels.
pub(super) const BODY_HEIGHT: f32 = TRAITS.body_height;
/// Points de vie retirés au moine au contact.
const CONTACT_DAMAGE: f32 = 1.0;
/// Vitesse, en pixels par seconde (le moine va à 300).
const SPEED: f32 = 130.0;
/// Entre deux attaques, elle reste entre ces deux distances du moine.
const DISTANCE_RANGE: (f32, f32) = (230.0, 400.0);
/// Temps où elle n'est plus là, puis temps qu'elle met à réapparaître.
const ABSENCE_SECONDS: f32 = 0.7;
const RETURN_SECONDS: f32 = 0.6;
/// Elle réapparaît à cette distance du moine, de l'autre côté de lui.
const RETURN_DISTANCE: f32 = 240.0;

/// Fait apparaître l'Abbesse à `position`.
pub(super) fn spawn_abbess(commands: &mut Commands, assets: &AbbessAssets, position: Vec2) {
    commands.spawn((
        Boss { name: BOSS_NAME },
        Abbess::default(),
        Flying,
        ContactDamage {
            damage: CONTACT_DAMAGE,
        },
        TRAITS.body(&assets.body, position),
    ));
}

fn enrage_abbesses(
    mut commands: Commands,
    assets: Res<AbbessAssets>,
    mut abbesses: Query<(Entity, &mut Abbess, &Health), Awake<Abbess>>,
) {
    for (entity, mut abbess, health) in &mut abbesses {
        if has_lost_half(health) && abbess.routine.enrage(assets.roar_seconds()) {
            info!("L'Abbesse s'énerve !");
            commands.entity(entity).with_child(assets.enraged_aura());
        }
    }
}

/// Fait avancer la routine de l'Abbesse et commence ses attaques.
fn run_abbesses(
    mut commands: Commands,
    around: Surroundings,
    assets: Res<AbbessAssets>,
    seal: Res<ArrivalSeal>,
    mut abbesses: Query<(Entity, &mut Abbess, &mut Transform), Awake<Abbess>>,
) {
    let Some(monk) = around.monk() else {
        return;
    };
    for (entity, mut abbess, mut transform) in &mut abbesses {
        let position = transform.translation.truncate();
        let started = abbess.routine.tick(around.delta_secs());
        let phase = abbess.routine.phase();
        match started {
            Some(Step::Striking(Spell::Spiral)) => {
                abbess.spiral = feathers::Spiral::towards(monk - position);
            }
            Some(Step::Striking(Spell::Flight)) => {
                // Sans camp, aucune arme ne la touche.
                commands
                    .entity(entity)
                    .insert(Visibility::Hidden)
                    .remove::<Team>();
                let landing = landing_place(position, monk);
                transform.translation = landing.extend(transform.translation.z);
                commands
                    .entity(entity)
                    .with_child(landing_seal(&seal, Spell::Flight.strike(phase)));
            }
            Some(Step::Striking(Spell::Crows)) => {
                crows::call_crows(&mut commands, &assets, position, monk, phase);
            }
            Some(Step::Resting) if abbess.is_landing => {
                abbess.is_landing = false;
                feathers::burst(&mut commands, &assets, position, phase);
            }
            Some(Step::Preparing(_) | Step::Resting | Step::Roaring) | None => {}
        }
    }
}

/// Où réapparaît l'Abbesse : de l'autre côté du moine.
fn landing_place(from: Vec2, monk: Vec2) -> Vec2 {
    monk + (monk - from).try_normalize().unwrap_or(Vec2::Y) * RETURN_DISTANCE
}

/// Le sceau qui brille là où elle va revenir. Porté par l'Abbesse, il reste
/// avec elle dans la salle même si un mur la retient, et on le voit alors
/// qu'elle est cachée.
fn landing_seal(seal: &ArrivalSeal, seconds: f32) -> impl Bundle + use<> {
    (
        OneShotEffect,
        SpriteAnimation::new(&seal.0).lasting(seconds),
        Transform::from_xyz(0.0, -BODY_HEIGHT, GROUND_EFFECT_Z),
        Visibility::Visible,
    )
}

/// La montre à nouveau, et la rend vulnérable, un peu avant ses plumes.
fn return_from_flight(
    mut commands: Commands,
    mut abbesses: Query<(Entity, &mut Abbess), Awake<Abbess>>,
) {
    for (entity, mut abbess) in &mut abbesses {
        let is_back = abbess.routine.step() == Step::Striking(Spell::Flight)
            && abbess.routine.left() <= RETURN_SECONDS;
        if is_back && !abbess.is_landing {
            abbess.is_landing = true;
            commands
                .entity(entity)
                .insert((Team::Enemies, Visibility::Inherited));
        }
    }
}

/// Entre deux attaques, elle garde ses distances.
fn float_abbesses(
    around: Surroundings,
    mut abbesses: Query<(&Abbess, &mut Transform), Awake<Abbess>>,
) {
    let Some(monk) = around.monk() else {
        return;
    };
    for (abbess, mut transform) in &mut abbesses {
        let position = transform.translation.truncate();
        if let Some(goal) = abbess.destination(position, monk, &around) {
            let step = (goal - position).clamp_length_max(around.stride(SPEED, false));
            transform.translation += step.extend(0.0);
        }
    }
}

impl Abbess {
    /// Où elle veut aller. `None` si elle est bien où elle est, ou occupée.
    fn destination(&self, position: Vec2, monk: Vec2, around: &Surroundings) -> Option<Vec2> {
        (self.routine.step() == Step::Resting)
            .then(|| keep_distance(position, monk, DISTANCE_RANGE, around.obstacles()))
            .flatten()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn comes_back_on_the_other_side_of_the_monk() {
        let place = landing_place(Vec2::X * 500.0, Vec2::X * 100.0);
        assert_eq!(place, Vec2::X * (100.0 - RETURN_DISTANCE));
    }
}
