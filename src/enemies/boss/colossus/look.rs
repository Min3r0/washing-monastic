//! Apparence du Colosse : ses animations, et laquelle jouer selon l'étape.

use bevy::prelude::*;

use super::{BODY_HEIGHT, Blow, Colossus};
use crate::enemies::body::{BodyClips, play_lasting};
use crate::enemies::boss::routine::{Attack, Step};
use crate::enemies::boss::{AURA_DEPTH, load_effects};
use crate::enemies::faces_right;
use crate::enemies::steering::{Awake, Surroundings};
use crate::sprites::{Clip, ClipLoader, Pivot, SheetSource, SpriteAnimation, sheet_source};

const SHEETS: SheetSource = sheet_source!("personnages/colosse", "colosse.json");

/// Un geste : l'annonce, puis le coup.
struct Gesture {
    preparation: Clip,
    strike: Clip,
}

/// Les animations du Colosse et de ses attaques.
#[derive(Resource)]
pub(in crate::enemies) struct ColossusAssets {
    pub(super) body: BodyClips,
    pub(super) slam_ring: Clip,
    pub(super) shock: Clip,
    pub(super) spike_ring: Clip,
    pub(super) spike: Clip,
    pub(super) skull_ring: Clip,
    pub(super) skull: Clip,
    pub(super) shard: Clip,
    pub(super) shard_impact: Clip,
    walk: Clip,
    roar: Clip,
    aura: Clip,
    slam: Gesture,
    spikes: Gesture,
    skulls: Gesture,
}

impl FromWorld for ColossusAssets {
    fn from_world(world: &mut World) -> Self {
        let mut loader = ClipLoader::new(world);
        let clips = loader.load(SHEETS, Pivot::AboveGround(BODY_HEIGHT));
        let effects = load_effects(&mut loader);
        let gesture = |preparation, strike| Gesture {
            preparation: clips.clip(preparation),
            strike: clips.clip(strike),
        };
        Self {
            body: BodyClips::new(&loader, &clips),
            slam_ring: effects.clip("danger-frappe"),
            shock: effects.clip("choc-frappe"),
            spike_ring: effects.clip("danger-pic"),
            spike: effects.clip("pic"),
            skull_ring: effects.clip("danger-crane"),
            skull: effects.clip("crane"),
            shard: effects.clip("os"),
            shard_impact: effects.clip("impact-os"),
            walk: clips.clip("marche"),
            roar: clips.clip("phase-2"),
            aura: clips.clip("aura-phase-2"),
            slam: gesture("frappe-preparation", "frappe"),
            spikes: gesture("pics-preparation", "pics"),
            skulls: gesture("pluie-preparation", "pluie"),
        }
    }
}

impl ColossusAssets {
    /// Durée du cri qui ouvre la seconde phase, en secondes.
    pub(super) fn roar_seconds(&self) -> f32 {
        self.roar.duration()
    }

    /// Le brasier qui l'entoure en seconde phase, à ajouter comme enfant.
    pub(super) fn enraged_aura(&self) -> impl Bundle + use<> {
        (
            SpriteAnimation::new(&self.aura),
            Transform::from_xyz(0.0, 0.0, AURA_DEPTH),
        )
    }

    fn gesture(&self, blow: Blow) -> &Gesture {
        match blow {
            Blow::Slam => &self.slam,
            Blow::Spikes => &self.spikes,
            Blow::Skulls => &self.skulls,
        }
    }
}

/// Choisit l'animation du Colosse selon l'étape de sa routine.
pub(super) fn animate_colossi(
    around: Surroundings,
    assets: Res<ColossusAssets>,
    mut colossi: Query<(&Colossus, &Transform, &mut SpriteAnimation), Awake<Colossus>>,
) {
    for (colossus, transform, mut animation) in &mut colossi {
        let phase = colossus.routine.phase();
        match colossus.routine.step() {
            Step::Resting => {
                let position = transform.translation.truncate();
                let monk = around.monk().unwrap_or(position);
                animation.set_mirrored(faces_right(monk - position));
                animation.play(if colossus.is_walking(position, monk) {
                    &assets.walk
                } else {
                    &assets.body.idle
                });
            }
            Step::Preparing(blow) => {
                let clip = &assets.gesture(blow).preparation;
                play_lasting(&mut animation, clip, blow.preparation(phase));
            }
            Step::Striking(blow) => {
                let clip = &assets.gesture(blow).strike;
                play_lasting(&mut animation, clip, blow.strike(phase));
            }
            Step::Roaring => animation.play(&assets.roar),
        }
    }
}
