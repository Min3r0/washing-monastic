//! Dame blanche : un spectre qui disparaît et revient dans le dos du moine.
//!
//! Elle flotte lentement vers lui, au travers des obstacles, puis s'efface :
//! aucune arme ne la touche alors. Elle réapparaît derrière lui et hurle ; un
//! cercle au sol montre jusqu'où porte son cri. Essoufflée, elle reste un
//! moment à portée des coups.

use bevy::prelude::*;

use super::body::{BodyClips, Traits, carried_ring, load_effects, play_lasting};
use super::faces_right;
use super::steering::{Awake, Surroundings, step_up_to};
use crate::combat::{Blast, Incensed, Knockback, Stunned, Team};
use crate::obstacles::Flying;
use crate::sprites::{
    Clip, ClipLoader, EFFECT_Z, Pivot, SheetSource, SpriteAnimation, one_shot_effect, sheet_source,
};

/// Prépare l'apparence des dames blanches et les fait agir.
pub(super) struct WhiteLadyPlugin;

impl Plugin for WhiteLadyPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WhiteLadyAssets>()
            .add_systems(Update, (run_white_ladies, animate_white_ladies).chain());
    }
}

/// Comportement de dame blanche.
#[derive(Component, Debug, Clone, Copy)]
pub(super) struct WhiteLady {
    haunting: Haunting,
    /// Temps restant avant l'étape suivante, en secondes.
    left: f32,
}

/// Les étapes de sa hantise, toujours dans cet ordre.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Haunting {
    /// Elle flotte vers le moine.
    Drifting,
    /// Elle s'efface.
    Fading,
    /// Elle n'est plus là.
    Gone,
    /// Elle réapparaît et prend son souffle.
    Appearing,
    /// Elle vient de crier.
    Breathless,
}

const TRAITS: Traits = Traits {
    health: 3.0,
    faith: 20,
    coins: 3,
    radius: 18.0,
    body_height: 48.0,
    shadow_scale: 0.8,
};
/// Hauteur du centre du corps au-dessus du sol, en pixels.
pub(super) const BODY_HEIGHT: f32 = TRAITS.body_height;
/// Vitesse, en pixels par seconde (le moine va à 300).
const SPEED: f32 = 90.0;
/// Elle ne flotte pas plus près du moine que cette distance.
const DRIFT_STOP_DISTANCE: f32 = 110.0;
/// Elle réapparaît à cette distance du moine, derrière lui.
const AMBUSH_DISTANCE: f32 = 85.0;
/// Son cri. Le rayon est celui du cercle dessiné au sol.
const SCREAM: Blast = Blast {
    radius: 112.0,
    damage: 1.0,
};

const SHEETS: SheetSource = sheet_source!("personnages/dame-blanche", "dame-blanche.json");

/// Les animations partagées par toutes les dames blanches.
#[derive(Resource)]
pub(super) struct WhiteLadyAssets {
    body: BodyClips,
    fade: Clip,
    appear: Clip,
    scream: Clip,
    ring: Clip,
    wave: Clip,
}

impl FromWorld for WhiteLadyAssets {
    fn from_world(world: &mut World) -> Self {
        let mut loader = ClipLoader::new(world);
        let clips = loader.load(SHEETS, Pivot::AboveGround(BODY_HEIGHT));
        let effects = load_effects(&mut loader);
        Self {
            body: BodyClips::new(&loader, &clips),
            fade: clips.clip("disparition"),
            appear: clips.clip("retour"),
            scream: clips.clip("cri"),
            ring: effects.clip("danger-dame-blanche"),
            wave: effects.clip("cri-dame-blanche"),
        }
    }
}

impl Haunting {
    /// Durée de l'étape, en secondes.
    fn duration(self) -> f32 {
        match self {
            Self::Drifting => 2.2,
            Self::Fading => 0.4,
            Self::Gone => 0.7,
            Self::Appearing => 0.8,
            Self::Breathless => 1.3,
        }
    }

    fn next(self) -> Self {
        match self {
            Self::Drifting => Self::Fading,
            Self::Fading => Self::Gone,
            Self::Gone => Self::Appearing,
            Self::Appearing => Self::Breathless,
            Self::Breathless => Self::Drifting,
        }
    }
}

impl WhiteLady {
    /// Une dame blanche qui commence l'étape `haunting`.
    fn starting(haunting: Haunting) -> Self {
        Self {
            haunting,
            left: haunting.duration(),
        }
    }

    /// Avance de `delta_secs` secondes, et renvoie l'étape qui commence, s'il y
    /// en a une.
    fn tick(&mut self, delta_secs: f32) -> Option<Haunting> {
        self.left -= delta_secs;
        if self.left > 0.0 {
            return None;
        }
        *self = Self::starting(self.haunting.next());
        Some(self.haunting)
    }
}

/// Fait apparaître une dame blanche à `position`.
pub(super) fn spawn_white_lady(commands: &mut Commands, assets: &WhiteLadyAssets, position: Vec2) {
    commands.spawn((
        WhiteLady::starting(Haunting::Drifting),
        Flying,
        Knockback::default(),
        TRAITS.body(&assets.body, position),
    ));
}

/// L'endroit d'où surprendre le moine : dans son dos, si elle était devant.
fn ambush_place(lady: Vec2, monk: Vec2) -> Vec2 {
    monk + (monk - lady).try_normalize().unwrap_or(Vec2::Y) * AMBUSH_DISTANCE
}

fn run_white_ladies(
    mut commands: Commands,
    around: Surroundings,
    assets: Res<WhiteLadyAssets>,
    mut ladies: Query<
        (
            Entity,
            &mut WhiteLady,
            &mut Transform,
            &mut Visibility,
            Has<Incensed>,
            Has<Stunned>,
        ),
        Awake<WhiteLady>,
    >,
) {
    let Some(monk) = around.monk() else {
        return;
    };
    for (entity, mut lady, mut transform, mut visibility, is_incensed, is_stunned) in &mut ladies {
        // Étourdie, elle en perd son cri. Partie, plus rien ne l'arrête.
        if is_stunned && lady.haunting != Haunting::Gone {
            *lady = WhiteLady::starting(Haunting::Drifting);
            continue;
        }
        let position = transform.translation.truncate();
        if lady.haunting == Haunting::Drifting {
            let stride = around.stride(SPEED, is_incensed);
            let step = step_up_to(position, monk, DRIFT_STOP_DISTANCE, stride);
            transform.translation += step.extend(0.0);
        }
        match lady.tick(around.delta_secs()) {
            Some(Haunting::Gone) => {
                *visibility = Visibility::Hidden;
                // Sans camp, aucune arme ne la touche.
                commands.entity(entity).remove::<Team>();
            }
            Some(Haunting::Appearing) => {
                let place = ambush_place(position, monk);
                transform.translation = place.extend(transform.translation.z);
                *visibility = Visibility::Inherited;
                let breath = Haunting::Appearing.duration();
                commands
                    .entity(entity)
                    .insert(Team::Enemies)
                    .with_child(carried_ring(&assets.ring, breath));
            }
            Some(Haunting::Breathless) => scream(&mut commands, &assets, position),
            Some(Haunting::Drifting | Haunting::Fading) | None => {}
        }
    }
}

fn scream(commands: &mut Commands, assets: &WhiteLadyAssets, position: Vec2) {
    commands.spawn((
        SCREAM,
        Team::Enemies,
        Transform::from_translation(position.extend(0.0)),
    ));
    commands.spawn(one_shot_effect(
        SpriteAnimation::new(&assets.wave),
        position.extend(EFFECT_Z),
    ));
}

fn animate_white_ladies(
    around: Surroundings,
    assets: Res<WhiteLadyAssets>,
    mut ladies: Query<(&WhiteLady, &Transform, &mut SpriteAnimation), Awake<WhiteLady>>,
) {
    for (lady, transform, mut animation) in &mut ladies {
        if let Some(monk) = around.monk() {
            animation.set_mirrored(faces_right(monk - transform.translation.truncate()));
        }
        let clip = match lady.haunting {
            Haunting::Drifting => {
                animation.play(&assets.body.idle);
                continue;
            }
            Haunting::Fading | Haunting::Gone => &assets.fade,
            Haunting::Appearing => &assets.appear,
            Haunting::Breathless => &assets.scream,
        };
        play_lasting(&mut animation, clip, lady.haunting.duration());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn comes_back_on_the_other_side_of_the_monk() {
        let place = ambush_place(Vec2::X * 300.0, Vec2::X * 100.0);
        assert_eq!(place, Vec2::X * (100.0 - AMBUSH_DISTANCE));
    }

    #[test]
    fn haunts_in_a_loop() {
        let mut lady = WhiteLady::starting(Haunting::Drifting);
        let steps: Vec<Haunting> = (0..5).filter_map(|_| lady.tick(10.0)).collect();
        assert_eq!(
            steps,
            [
                Haunting::Fading,
                Haunting::Gone,
                Haunting::Appearing,
                Haunting::Breathless,
                Haunting::Drifting
            ]
        );
    }
}
