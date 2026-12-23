//! Les herses des pénitences : un cierge par rang, allumé ou éteint.

use bevy::prelude::*;
use bevy::sprite::Anchor;

use super::hall::Highlight;
use super::stations::{Station, all_stations};
use crate::penances::{Penance, Penances};
use crate::run::RunScoped;
use crate::sprites::{
    Clip, ClipLoader, Pivot, SheetSource, SpriteAnimation, depth_of_ground, sheet_source,
};

const SHEETS: SheetSource = sheet_source!("monastere", "cierges.json");

/// Hauteur du pied des cierges au-dessus du sol, en pixels.
const CANDLE_BASE: f32 = 41.0;
/// Écart entre deux coupelles voisines de la herse, en pixels.
const CUP_SPACING: f32 = 24.0;
/// Hauteur du milieu du halo, sur les cierges.
const HALO_HEIGHT: f32 = 58.0;
/// Les herses, comme les autels, passent devant le moine dès que ses pieds sont plus hauts que
/// les leurs : quand il vient du milieu de la salle, il ne cache pas les cierges.
pub(super) const FRONT_LEAD: f32 = 60.0;
/// Les cierges passent devant la herse.
const CANDLE_DEPTH: f32 = 0.000_04;

/// Les images des herses et des cierges.
#[derive(Resource)]
pub(super) struct CandleLook {
    racks: [(Penance, Handle<Image>); Penance::ALL.len()],
    lit: Clip,
    unlit: Clip,
}

impl FromWorld for CandleLook {
    fn from_world(world: &mut World) -> Self {
        let mut loader = ClipLoader::new(world);
        let clips = loader.load(SHEETS, Pivot::Center);
        Self {
            racks: Penance::ALL.map(|penance| (penance, loader.image(rack_image_path(penance)))),
            lit: clips.clip("allume").standing(),
            unlit: clips.clip("eteint").standing(),
        }
    }
}

fn rack_image_path(penance: Penance) -> &'static str {
    match penance {
        Penance::Haste => "monastere/penitence-celerite.png",
        Penance::Legion => "monastere/penitence-legion.png",
        Penance::Endurance => "monastere/penitence-endurance.png",
        Penance::Mortification => "monastere/penitence-mortification.png",
        Penance::Fasting => "monastere/penitence-jeune.png",
    }
}

/// Un cierge d'une herse.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Candle {
    penance: Penance,
    /// Son rang : il est allumé quand il y a plus de cierges allumés que ça.
    rank: u8,
}

impl Candle {
    fn is_lit(self, penances: Penances) -> bool {
        penances.candles(self.penance) > self.rank
    }
}

/// Pose les herses et leurs cierges, éteints.
pub(super) fn spawn_racks(mut commands: Commands, look: Res<CandleLook>) {
    for (station, foot) in all_stations() {
        let Station::Penance(penance) = station else {
            continue;
        };
        let Some((_, rack)) = look.racks.iter().find(|(other, _)| *other == penance) else {
            continue;
        };
        let depth = depth_of_ground(foot.y - FRONT_LEAD);
        commands.spawn((
            RunScoped,
            Highlight {
                station,
                // Lui reste derrière le moine.
                center: (foot + Vec2::Y * HALO_HEIGHT).extend(depth_of_ground(foot.y)),
            },
            Sprite::from_image(rack.clone()),
            Anchor::BOTTOM_CENTER,
            Transform::from_translation(foot.extend(depth)),
        ));
        for rank in 0..penance.max_candles() {
            let offset = Vec2::new(cup_offset(rank, penance.max_candles()), CANDLE_BASE);
            commands.spawn((
                RunScoped,
                Candle { penance, rank },
                SpriteAnimation::new(&look.unlit),
                Transform::from_translation((foot + offset).extend(depth + CANDLE_DEPTH)),
            ));
        }
    }
}

/// Abscisse du cierge `rank` par rapport au milieu de sa herse, qui a trois
/// coupelles : `count` cierges y sont répartis de façon symétrique.
fn cup_offset(rank: u8, count: u8) -> f32 {
    match (rank, count) {
        (0, 2..) => -CUP_SPACING,
        (1, 2) | (2, _) => CUP_SPACING,
        _ => 0.0,
    }
}

/// Allume et éteint les cierges selon les pénitences choisies.
pub(super) fn light_candles(
    penances: Res<Penances>,
    look: Res<CandleLook>,
    mut candles: Query<(&Candle, &mut SpriteAnimation)>,
) {
    for (candle, mut animation) in &mut candles {
        animation.play(if candle.is_lit(*penances) {
            &look.lit
        } else {
            &look.unlit
        });
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    #[test]
    fn every_rack_has_its_image() {
        let sprites = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/sprites");
        for path in Penance::ALL.map(rack_image_path) {
            assert!(sprites.join(path).is_file(), "{path} manque");
        }
    }

    #[test]
    fn candles_are_spread_evenly_on_the_three_cups() {
        for penance in Penance::ALL {
            let count = penance.max_candles();
            let offsets: Vec<f32> = (0..count).map(|rank| cup_offset(rank, count)).collect();
            assert!(offsets.is_sorted_by(|a, b| a < b), "{offsets:?}");
            assert!(offsets.iter().sum::<f32>().abs() < 1e-6, "{offsets:?}");
        }
    }
}
