//! Croisé damné : lent et solide, il avance derrière son bouclier.
//!
//! Le bouclier arrête entièrement les premiers coups. Une fois brisé, il se
//! relève si le croisé n'est plus touché pendant un moment : mieux vaut finir
//! ce qu'on a commencé. De près, il lève son épée avant de frapper devant
//! lui, ce qui laisse le temps de reculer.

use bevy::prelude::*;

use super::body::{BodyClips, Traits, load_effects, play_lasting};
use super::faces_right;
use super::steering::{Awake, Surroundings};
use crate::combat::{Blast, Health, Incensed, Knockback, Stunned, Team};
use crate::sprites::{
    Clip, ClipLoader, EFFECT_Z, Pivot, SheetSource, SpriteAnimation, one_shot_effect, sheet_source,
};

/// Prépare l'apparence des croisés et les fait agir.
pub(super) struct CrusaderPlugin;

impl Plugin for CrusaderPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CrusaderAssets>().add_systems(
            Update,
            (run_crusaders, hold_shields, animate_crusaders).chain(),
        );
    }
}

/// Comportement de croisé damné.
#[derive(Component, Debug, Clone, Copy)]
pub(super) struct Crusader {
    stance: Stance,
    /// Coups que son bouclier pouvait encore arrêter à l'image précédente.
    known_shield: u8,
    /// Temps avant qu'il relève son bouclier s'il n'est pas touché, en secondes.
    rearm_in: f32,
}

/// Ce que fait un croisé.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Stance {
    /// Il marche vers le moine.
    Marching,
    /// Il lève son épée dans une direction, encore pour ce nombre de secondes.
    Raising { direction: Vec2, left: f32 },
    /// Il vient de frapper et reprend son souffle.
    Recovering(f32),
}

const TRAITS: Traits = Traits {
    health: 4.0,
    faith: 20,
    coins: 3,
    radius: 20.0,
    body_height: 48.0,
    shadow_scale: 1.15,
};
/// Hauteur du centre du corps au-dessus des pieds, en pixels.
pub(super) const BODY_HEIGHT: f32 = TRAITS.body_height;
/// Vitesse, en pixels par seconde (le moine va à 300).
const SPEED: f32 = 105.0;
/// Coups arrêtés par le bouclier.
const SHIELD_HITS: u8 = 2;
/// Temps sans être touché avant de relever le bouclier, en secondes.
const REARM_SECONDS: f32 = 4.0;
/// Il lève son épée à cette distance du moine.
const STRIKE_DISTANCE: f32 = 72.0;
/// Durée de l'annonce, puis du repos après le coup, en secondes.
const RAISE_SECONDS: f32 = 0.55;
const RECOVER_SECONDS: f32 = 0.7;
/// Le coup d'épée : un cercle devant lui, à cette distance de son centre.
const SLASH_OFFSET: f32 = 48.0;
const SLASH: Blast = Blast {
    radius: 46.0,
    damage: 1.0,
};
/// Un coup arrêté fait des étincelles au milieu du bouclier.
const SPARK_OFFSET: f32 = 16.0;

const SHEETS: SheetSource = sheet_source!("personnages/croise", "croise.json");

/// Les animations d'un croisé, avec ou sans son bouclier.
struct Gestures {
    idle: Clip,
    walk: Clip,
    raise: Clip,
    strike: Clip,
}

/// Les animations partagées par tous les croisés.
#[derive(Resource)]
pub(super) struct CrusaderAssets {
    body: BodyClips,
    shielded: Gestures,
    bare: Gestures,
    spark: Clip,
}

impl FromWorld for CrusaderAssets {
    fn from_world(world: &mut World) -> Self {
        let mut loader = ClipLoader::new(world);
        let clips = loader.load(SHEETS, Pivot::AboveGround(BODY_HEIGHT));
        Self {
            body: BodyClips::new(&loader, &clips),
            shielded: Gestures {
                idle: clips.clip("idle"),
                walk: clips.clip("marche"),
                raise: clips.clip("preparation"),
                strike: clips.clip("attaque"),
            },
            bare: Gestures {
                idle: clips.clip("idle-sans-bouclier"),
                walk: clips.clip("marche-sans-bouclier"),
                raise: clips.clip("preparation-sans-bouclier"),
                strike: clips.clip("attaque-sans-bouclier"),
            },
            spark: load_effects(&mut loader).clip("bouclier-touche"),
        }
    }
}

/// Fait apparaître un croisé à `position`, bouclier levé.
pub(super) fn spawn_crusader(commands: &mut Commands, assets: &CrusaderAssets, position: Vec2) {
    commands.spawn((
        Crusader {
            stance: Stance::Marching,
            known_shield: 0,
            // Il lève son bouclier dès sa sortie de terre.
            rearm_in: 0.0,
        },
        Knockback::default(),
        TRAITS.body(&assets.body, position),
    ));
}

impl Stance {
    /// Ce qu'il fait après `delta_secs` secondes, si le moine est à
    /// `to_monk` de lui, et s'il frappe maintenant.
    fn next(self, delta_secs: f32, to_monk: Vec2) -> (Self, Option<Vec2>) {
        match self {
            Self::Marching if to_monk.length() <= STRIKE_DISTANCE => {
                let raising = Self::Raising {
                    direction: to_monk.try_normalize().unwrap_or(Vec2::NEG_Y),
                    left: RAISE_SECONDS,
                };
                (raising, None)
            }
            Self::Marching => (self, None),
            Self::Raising { direction, left } if left > delta_secs => {
                let left = left - delta_secs;
                (Self::Raising { direction, left }, None)
            }
            Self::Raising { direction, .. } => (Self::Recovering(RECOVER_SECONDS), Some(direction)),
            Self::Recovering(left) if left > delta_secs => {
                (Self::Recovering(left - delta_secs), None)
            }
            Self::Recovering(_) => (Self::Marching, None),
        }
    }
}

fn run_crusaders(
    mut commands: Commands,
    around: Surroundings,
    mut crusaders: Query<
        (&mut Crusader, &mut Transform, Has<Incensed>, Has<Stunned>),
        Awake<Crusader>,
    >,
) {
    let Some(monk) = around.monk() else {
        return;
    };
    for (mut crusader, mut transform, is_incensed, is_stunned) in &mut crusaders {
        if is_stunned {
            // Son geste est interrompu.
            crusader.stance = Stance::Marching;
            continue;
        }
        let position = transform.translation.truncate();
        let (next_stance, blow) = crusader.stance.next(around.delta_secs(), monk - position);
        crusader.stance = next_stance;
        if let Some(direction) = blow {
            let center = position + direction * SLASH_OFFSET;
            commands.spawn((
                SLASH,
                Team::Enemies,
                Transform::from_translation(center.extend(0.0)),
            ));
        }
        if next_stance == Stance::Marching {
            let stride = around.stride(SPEED, is_incensed);
            let step = around.step_towards(position, monk, TRAITS.radius, stride);
            transform.translation += step.extend(0.0);
        }
    }
}

/// Fait des étincelles quand le bouclier arrête un coup, et le relève quand le
/// croisé est resté tranquille assez longtemps.
fn hold_shields(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<CrusaderAssets>,
    mut crusaders: Query<
        (&mut Crusader, &mut Health, &Transform, &SpriteAnimation),
        Awake<Crusader>,
    >,
) {
    for (mut crusader, mut health, transform, animation) in &mut crusaders {
        if health.shield() < crusader.known_shield {
            let side = if animation.is_mirrored() { 1.0 } else { -1.0 };
            let place = transform.translation.truncate() + Vec2::X * side * SPARK_OFFSET;
            commands.spawn(one_shot_effect(
                SpriteAnimation::new(&assets.spark),
                place.extend(EFFECT_Z),
            ));
        }
        crusader.rearm_in = if health.is_changed() && crusader.rearm_in > 0.0 {
            REARM_SECONDS
        } else {
            (crusader.rearm_in - time.delta_secs()).max(0.0)
        };
        if health.shield() < SHIELD_HITS && crusader.rearm_in <= 0.0 {
            // Sans le signaler à Bevy : une vie « changée » veut dire « blessée ».
            health.bypass_change_detection().raise_shield(SHIELD_HITS);
            crusader.rearm_in = REARM_SECONDS;
        }
        crusader.known_shield = health.shield();
    }
}

fn animate_crusaders(
    around: Surroundings,
    assets: Res<CrusaderAssets>,
    mut crusaders: Query<
        (
            &Crusader,
            &Health,
            &Transform,
            Has<Stunned>,
            &mut SpriteAnimation,
        ),
        Awake<Crusader>,
    >,
) {
    for (crusader, health, transform, is_stunned, mut animation) in &mut crusaders {
        let gestures = if health.shield() > 0 {
            &assets.shielded
        } else {
            &assets.bare
        };
        let Some(monk) = around.monk().filter(|_| !is_stunned) else {
            animation.play(&gestures.idle);
            continue;
        };
        match crusader.stance {
            Stance::Marching => {
                animation.set_mirrored(faces_right(monk - transform.translation.truncate()));
                animation.play(&gestures.walk);
            }
            Stance::Raising { direction, left } => {
                animation.set_mirrored(faces_right(direction));
                if !animation.is_playing(&gestures.raise) {
                    // Si le bouclier vient de se briser, le geste reprend où il en était.
                    animation.play_from(&gestures.raise, RAISE_SECONDS - left);
                }
            }
            Stance::Recovering(_) => {
                play_lasting(&mut animation, &gestures.strike, RECOVER_SECONDS);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raises_the_sword_before_striking_where_the_monk_was() {
        let near = Vec2::X * STRIKE_DISTANCE;
        let (raising, strike) = Stance::Marching.next(0.1, near);
        assert_eq!(strike, None);
        // Le moine est passé derrière lui : le coup part quand même devant.
        let (recovering, strike) = raising.next(RAISE_SECONDS, -near);
        assert_eq!(strike, Some(Vec2::X));
        let (marching, strike) = recovering.next(RECOVER_SECONDS, near);
        assert_eq!((marching, strike), (Stance::Marching, None));
    }

    #[test]
    fn marches_on_while_the_monk_is_far() {
        let far = Vec2::X * (STRIKE_DISTANCE + 1.0);
        assert_eq!(Stance::Marching.next(0.1, far), (Stance::Marching, None));
    }
}
