//! Apparence du Prieur : ses animations, et laquelle jouer selon ce qu'il fait.

use bevy::prelude::*;

use super::brain::{Action, Attack, Brain};
use super::{BODY_HEIGHT, DRIFT_STOP_DISTANCE, Prior};
use crate::enemies::{Emerging, Enemy, faces_right, player_position};
use crate::player::Player;
use crate::sprites::{
    Clip, ClipLoader, EFFECTS, Pivot, SHADOW_IMAGE, SheetSource, SpriteAnimation, sheet_source,
};

const SHEETS: SheetSource = sheet_source!("personnages/prieur", "prieur.json");

/// L'image de chaque incantation où les maléfices partent.
const FAN_RELEASE_FRAME: usize = 3;
const RING_RELEASE_FRAME: usize = 4;
/// Le cœur de la boule dans les images du maléfice (le reste est sa traînée).
const CURSE_PIVOT: Vec2 = Vec2::new(54.0, 23.0);
/// L'aura brûle juste derrière le boss.
const AURA_DEPTH: f32 = -0.001;

/// Les animations du boss et de ses maléfices.
#[derive(Resource)]
pub(in crate::enemies) struct PriorAssets {
    pub(super) arrival: Clip,
    pub(super) death: Clip,
    /// Le cri qui ouvre la seconde phase.
    pub(super) enrage: Clip,
    pub(super) summoning_seal: Clip,
    pub(super) shadow: Handle<Image>,
    pub(super) curse: Clip,
    pub(super) curse_impact: Clip,
    idle: Clip,
    drift: Clip,
    fan: Clip,
    ring: Clip,
    wind_up: Clip,
    charge: Clip,
    aura: Clip,
}

impl FromWorld for PriorAssets {
    fn from_world(world: &mut World) -> Self {
        let mut loader = ClipLoader::new(world);
        let clips = loader.load(SHEETS, Pivot::AboveGround(BODY_HEIGHT));
        let effects = loader.load(EFFECTS, Pivot::Center);
        Self {
            arrival: clips.clip("apparition"),
            death: clips.clip("mort"),
            enrage: clips.clip("phase-2"),
            summoning_seal: effects.clip("sceau-invocation"),
            shadow: loader.image(SHADOW_IMAGE),
            curse: effects.clip("malefice-prieur").with_pivot(CURSE_PIVOT),
            curse_impact: effects.clip("impact-prieur"),
            idle: clips.clip("idle"),
            drift: clips.clip("derive"),
            fan: clips.clip("eventail"),
            ring: clips.clip("cercle"),
            wind_up: clips.clip("charge-preparation"),
            charge: clips.clip("charge"),
            aura: clips.clip("aura-phase-2"),
        }
    }
}

/// Les flammes qui entourent le boss énervé, à ajouter comme enfant.
pub(super) fn enraged_aura(assets: &PriorAssets) -> impl Bundle {
    (
        SpriteAnimation::new(&assets.aura),
        Transform::from_xyz(0.0, 0.0, AURA_DEPTH),
    )
}

/// Choisit l'animation du boss selon ce que décide son cerveau.
pub(super) fn animate_priors(
    assets: Res<PriorAssets>,
    players: Query<&Transform, (With<Player>, Without<Enemy>)>,
    mut bosses: Query<(&Prior, &Transform, &mut SpriteAnimation), Without<Emerging>>,
) {
    let target = player_position(&players);
    for (boss, transform, mut animation) in &mut bosses {
        let to_player = target.map_or(Vec2::ZERO, |t| t - transform.translation.truncate());
        match boss.brain.action() {
            Action::WindingUp => {
                animation.set_mirrored(faces_right(boss.charge_direction));
                if !animation.is_playing(&assets.wind_up) {
                    let duration = boss.brain.remaining();
                    animation.restart_lasting(&assets.wind_up, duration);
                }
            }
            Action::Charging => animation.play(&assets.charge),
            Action::Resting => {
                animation.set_mirrored(faces_right(to_player));
                if let Some((clip, progress)) = incantation(&boss.brain, &assets) {
                    if !animation.is_playing(clip) {
                        animation.play_from(clip, progress);
                    }
                } else if !is_finishing_a_move(&animation, &assets) {
                    let moving = to_player.length() > DRIFT_STOP_DISTANCE;
                    animation.play(if moving { &assets.drift } else { &assets.idle });
                }
            }
        }
    }
}

/// L'incantation à jouer avant la prochaine salve, et où elle en est en
/// secondes : elle commence en avance pour que les maléfices partent au bon
/// moment du geste. `None` tant qu'il est trop tôt.
fn incantation<'a>(brain: &Brain, assets: &'a PriorAssets) -> Option<(&'a Clip, f32)> {
    let (attack, remaining) = brain.upcoming_attack()?;
    let (clip, release) = match attack {
        Attack::Fan => (&assets.fan, assets.fan.start_of(FAN_RELEASE_FRAME)),
        Attack::Ring => (&assets.ring, assets.ring.start_of(RING_RELEASE_FRAME)),
        Attack::Charge => return None,
    };
    (remaining <= release).then_some((clip, release - remaining))
}

/// Vrai pendant la fin d'un geste qu'il ne faut pas couper.
fn is_finishing_a_move(animation: &SpriteAnimation, assets: &PriorAssets) -> bool {
    [&assets.fan, &assets.ring, &assets.enrage]
        .into_iter()
        .any(|clip| animation.is_busy_with(clip))
}
