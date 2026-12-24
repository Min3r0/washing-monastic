//! Apparence de l'Abbesse : ses animations, et laquelle jouer selon l'étape.

use bevy::prelude::*;

use super::{Abbess, BODY_HEIGHT, RETURN_SECONDS, Spell};
use crate::enemies::body::{BodyClips, play_lasting};
use crate::enemies::boss::routine::{Attack, Step};
use crate::enemies::boss::{AURA_DEPTH, load_effects};
use crate::enemies::faces_right;
use crate::enemies::steering::{Awake, Surroundings};
use crate::sprites::{Clip, ClipLoader, Pivot, SheetSource, SpriteAnimation, sheet_source};

const SHEETS: SheetSource = sheet_source!("personnages/abbesse", "abbesse.json");

/// Les animations de l'Abbesse et de ses attaques.
#[derive(Resource)]
pub(in crate::enemies) struct AbbessAssets {
    pub(super) body: BodyClips,
    pub(super) feather: Clip,
    pub(super) feather_impact: Clip,
    pub(super) crow: Clip,
    drift: Clip,
    roar: Clip,
    aura: Clip,
    spiral_preparation: Clip,
    spiral: Clip,
    crows_preparation: Clip,
    crows: Clip,
    take_off: Clip,
    comeback: Clip,
}

impl FromWorld for AbbessAssets {
    fn from_world(world: &mut World) -> Self {
        let mut loader = ClipLoader::new(world);
        let clips = loader.load(SHEETS, Pivot::AboveGround(BODY_HEIGHT));
        let effects = load_effects(&mut loader);
        Self {
            body: BodyClips::new(&loader, &clips),
            feather: effects.clip("plume"),
            feather_impact: effects.clip("impact-plume"),
            crow: effects.clip("corbeau"),
            drift: clips.clip("derive"),
            roar: clips.clip("phase-2"),
            aura: clips.clip("aura-phase-2"),
            spiral_preparation: clips.clip("spirale-preparation"),
            spiral: clips.clip("spirale"),
            crows_preparation: clips.clip("nuee-preparation"),
            crows: clips.clip("nuee"),
            take_off: clips.clip("envol"),
            comeback: clips.clip("retour"),
        }
    }
}

impl AbbessAssets {
    /// Durée du cri qui ouvre la seconde phase, en secondes.
    pub(super) fn roar_seconds(&self) -> f32 {
        self.roar.duration()
    }

    /// Les flammes qui l'entourent en seconde phase, à ajouter comme enfant.
    pub(super) fn enraged_aura(&self) -> impl Bundle + use<> {
        (
            SpriteAnimation::new(&self.aura),
            Transform::from_xyz(0.0, 0.0, AURA_DEPTH),
        )
    }
}

/// Choisit l'animation de l'Abbesse selon l'étape de sa routine.
pub(super) fn animate_abbesses(
    around: Surroundings,
    assets: Res<AbbessAssets>,
    mut abbesses: Query<(&Abbess, &Transform, &mut SpriteAnimation), Awake<Abbess>>,
) {
    for (abbess, transform, mut animation) in &mut abbesses {
        let position = transform.translation.truncate();
        let monk = around.monk().unwrap_or(position);
        animation.set_mirrored(faces_right(monk - position));
        let (step, phase) = (abbess.routine.step(), abbess.routine.phase());
        let (clip, seconds) = match step {
            Step::Resting => {
                let is_moving = abbess.destination(position, monk, &around).is_some();
                animation.play(if is_moving {
                    &assets.drift
                } else {
                    &assets.body.idle
                });
                continue;
            }
            Step::Striking(Spell::Spiral) => {
                animation.play(&assets.spiral);
                continue;
            }
            Step::Roaring => (&assets.roar, assets.roar_seconds()),
            Step::Preparing(spell) => {
                let clip = match spell {
                    Spell::Spiral => &assets.spiral_preparation,
                    Spell::Flight => &assets.take_off,
                    Spell::Crows => &assets.crows_preparation,
                };
                (clip, spell.preparation(phase))
            }
            Step::Striking(Spell::Crows) => (&assets.crows, Spell::Crows.strike(phase)),
            // Cachée, elle attend le moment de revenir.
            Step::Striking(Spell::Flight) if !abbess.is_landing => continue,
            Step::Striking(Spell::Flight) => (&assets.comeback, RETURN_SECONDS),
        };
        play_lasting(&mut animation, clip, seconds);
    }
}
