//! L'image du rayon : un éclat sur l'ostensoir, un corps répété sur toute la
//! longueur et un éclat au bout.
//!
//! Le calcul part du centre du moine, l'image part de l'ostensoir : les deux
//! se rejoignent au bout du rayon.

use bevy::prelude::*;
use bevy::transform::TransformSystems;

use super::MonstranceBeam;
use super::focus::Power;
use crate::combat::WEAPON_EFFECTS;
use crate::sprites::{Clip, ClipLoader, ClipSet, PROJECTILE_Z, Pivot, SpriteAnimation};

/// Montre les rayons.
pub(super) struct BeamDisplayPlugin;

impl Plugin for BeamDisplayPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<BeamClips>()
            .add_systems(Update, add_beam_parts)
            .add_systems(PostUpdate, show_beams.before(TransformSystems::Propagate));
    }
}

/// Centre de l'ostensoir levé, depuis le centre du corps du moine tourné à
/// droite, de face. Il suit `depart_du_coup` dans `moine-ostensoir.json`.
const FRONT_TIP: Vec2 = Vec2::new(31.0, 33.0);
/// Le même, de dos et tourné à droite.
const BACK_TIP: Vec2 = Vec2::new(-12.0, 81.0);
/// Le pixel de l'éclat de départ posé sur l'ostensoir.
const START_PIVOT: Vec2 = Vec2::new(16.0, 28.0);
/// Distance entre l'ostensoir et la fin de l'éclat de départ, en pixels.
const START_LENGTH: f32 = 32.0;
/// Hauteur de l'image du corps du rayon, en pixels.
const BODY_HEIGHT: f32 = 40.0;

/// Un des trois morceaux de l'image d'un rayon.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum BeamPart {
    Start,
    Body,
    End,
}

/// L'image du rayon à chaque puissance, chargée une seule fois.
#[derive(Resource)]
struct BeamClips {
    faint: PowerClips,
    strong: PowerClips,
    blazing: PowerClips,
}

struct PowerClips {
    start: Clip,
    body: Clip,
    end: Clip,
}

impl FromWorld for BeamClips {
    fn from_world(world: &mut World) -> Self {
        let clips = ClipLoader::new(world).load(WEAPON_EFFECTS, Pivot::Center);
        Self {
            faint: PowerClips::new(&clips, 1),
            strong: PowerClips::new(&clips, 2),
            blazing: PowerClips::new(&clips, 3),
        }
    }
}

impl BeamClips {
    fn get(&self, power: Power, part: BeamPart) -> &Clip {
        let clips = match power {
            Power::Faint => &self.faint,
            Power::Strong => &self.strong,
            Power::Blazing => &self.blazing,
        };
        match part {
            BeamPart::Start => &clips.start,
            BeamPart::Body => &clips.body,
            BeamPart::End => &clips.end,
        }
    }
}

impl PowerClips {
    fn new(clips: &ClipSet, level: u8) -> Self {
        Self {
            start: clips
                .clip(&format!("rayon-depart-{level}"))
                .with_pivot(START_PIVOT),
            body: clips.clip(&format!("rayon-segment-{level}")),
            end: clips.clip(&format!("rayon-impact-{level}")),
        }
    }
}

/// Le trait à dessiner, depuis le centre du corps du moine.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Line {
    tip: Vec2,
    end: Vec2,
}

impl Line {
    fn of(beam: &MonstranceBeam, direction: Vec2) -> Self {
        let drawn_right = if beam.faces_back { BACK_TIP } else { FRONT_TIP };
        let side = if beam.faces_right { 1.0 } else { -1.0 };
        Self {
            tip: Vec2::new(side * drawn_right.x, drawn_right.y),
            end: direction * beam.length,
        }
    }

    /// Où poser `part`, et sa longueur. `None` si le rayon est trop court
    /// pour qu'on la voie.
    fn place(self, part: BeamPart) -> Option<(Vec2, f32)> {
        let body_length = self.tip.distance(self.end) - START_LENGTH;
        match part {
            BeamPart::End => Some((self.end, 0.0)),
            _ if body_length <= 0.0 => None,
            BeamPart::Start => Some((self.tip, START_LENGTH)),
            BeamPart::Body => {
                let start = self.tip.move_towards(self.end, START_LENGTH);
                Some((start.midpoint(self.end), body_length))
            }
        }
    }
}

/// Donne à chaque porteur d'ostensoir les morceaux de son rayon, éteints.
fn add_beam_parts(
    mut commands: Commands,
    clips: Res<BeamClips>,
    beams: Query<Entity, Added<MonstranceBeam>>,
) {
    for beam in &beams {
        for part in [BeamPart::Start, BeamPart::Body, BeamPart::End] {
            commands.spawn((
                part,
                ChildOf(beam),
                SpriteAnimation::new(clips.get(Power::Faint, part)),
                Visibility::Hidden,
            ));
        }
    }
}

/// Étire chaque rayon de l'ostensoir à sa cible, avec l'image de sa puissance.
fn show_beams(
    clips: Res<BeamClips>,
    beams: Query<(&MonstranceBeam, &Transform)>,
    mut parts: Query<
        (
            &BeamPart,
            &ChildOf,
            &mut Transform,
            &mut Visibility,
            &mut Sprite,
            &mut SpriteAnimation,
        ),
        Without<MonstranceBeam>,
    >,
) {
    for (part, holder, mut transform, mut visibility, mut sprite, mut animation) in &mut parts {
        let Ok((beam, holder_transform)) = beams.get(holder.parent()) else {
            continue;
        };
        let line = beam.direction().map(|direction| Line::of(beam, direction));
        let Some((line, (position, length))) =
            line.and_then(|line| Some((line, line.place(*part)?)))
        else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        // Toujours visible, même quand le moine clignote pendant son répit.
        visibility.set_if_neq(Visibility::Visible);
        animation.play(clips.get(beam.focus.power(), *part));
        // La profondeur est comptée depuis celle du moine.
        let depth = PROJECTILE_Z - holder_transform.translation.z;
        *transform = Transform::from_translation(position.extend(depth))
            .with_rotation(Quat::from_rotation_z((line.end - line.tip).to_angle()));
        if *part == BeamPart::Body {
            sprite.custom_size = Some(Vec2::new(length, BODY_HEIGHT));
            sprite.image_mode = SpriteImageMode::Tiled {
                tile_x: true,
                tile_y: false,
                stretch_value: 1.0,
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_parts_follow_one_another_up_to_the_end() {
        let line = Line {
            tip: Vec2::new(10.0, 0.0),
            end: Vec2::new(210.0, 0.0),
        };
        assert_eq!(line.place(BeamPart::Start), Some((line.tip, START_LENGTH)));
        let body_length = 200.0 - START_LENGTH;
        let middle = Vec2::new(210.0 - body_length / 2.0, 0.0);
        assert_eq!(line.place(BeamPart::Body), Some((middle, body_length)));
        assert_eq!(line.place(BeamPart::End), Some((line.end, 0.0)));
    }

    #[test]
    fn a_very_short_beam_only_shows_its_end() {
        let line = Line {
            tip: Vec2::ZERO,
            end: Vec2::X * (START_LENGTH / 2.0),
        };
        assert_eq!(line.place(BeamPart::Start), None);
        assert_eq!(line.place(BeamPart::Body), None);
        assert!(line.place(BeamPart::End).is_some());
    }

    #[test]
    fn it_leaves_from_the_side_the_monk_is_drawn_on() {
        let mut beam = MonstranceBeam::default();
        let tip = |beam: &MonstranceBeam| Line::of(beam, Vec2::X).tip;
        assert_eq!(tip(&beam), FRONT_TIP);
        beam.face(false, false);
        assert_eq!(tip(&beam), Vec2::new(-FRONT_TIP.x, FRONT_TIP.y));
        beam.face(true, true);
        assert_eq!(tip(&beam), BACK_TIP);
    }
}
