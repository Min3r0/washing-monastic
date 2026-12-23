//! Le bouclier de lumière devant le missel : il s'ouvre, tient et s'éteint
//! avec lui.

use bevy::prelude::*;
use bevy::transform::TransformSystems;

use super::{MissalGesture, MissalGuard};
use crate::combat::WEAPON_EFFECTS;
use crate::sprites::{Clip, ClipLoader, PROJECTILE_Z, Pivot, SpriteAnimation};

/// Montre les boucliers.
pub(super) struct ShieldDisplayPlugin;

impl Plugin for ShieldDisplayPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ShieldClips>()
            .add_systems(Update, add_shields)
            .add_systems(PostUpdate, show_shields.before(TransformSystems::Propagate));
    }
}

/// Distance entre le centre du moine et le milieu du bouclier, en pixels.
const SHIELD_OFFSET: f32 = 40.0;

/// L'image du bouclier d'un moine.
#[derive(Component, Debug)]
pub(super) struct Shield;

/// Les trois âges du bouclier, chargés une seule fois.
#[derive(Resource)]
struct ShieldClips {
    opening: Clip,
    open: Clip,
    closing: Clip,
}

impl FromWorld for ShieldClips {
    fn from_world(world: &mut World) -> Self {
        let clips = ClipLoader::new(world).load(WEAPON_EFFECTS, Pivot::Center);
        Self {
            opening: clips.clip("missel-bouclier-debut"),
            open: clips.clip("missel-bouclier"),
            closing: clips.clip("missel-bouclier-fin"),
        }
    }
}

/// Donne un bouclier, éteint, à chaque porteur de missel.
fn add_shields(
    mut commands: Commands,
    clips: Res<ShieldClips>,
    guards: Query<Entity, Added<MissalGuard>>,
) {
    for guard in &guards {
        commands.spawn((
            Shield,
            ChildOf(guard),
            SpriteAnimation::new(&clips.opening),
            Visibility::Hidden,
        ));
    }
}

/// Place chaque bouclier devant son moine, du côté de la visée.
fn show_shields(
    clips: Res<ShieldClips>,
    guards: Query<(&MissalGuard, &Transform), Without<Shield>>,
    mut shields: Query<
        (
            &ChildOf,
            &mut Transform,
            &mut Visibility,
            &mut SpriteAnimation,
        ),
        With<Shield>,
    >,
) {
    for (holder, mut transform, mut visibility, mut animation) in &mut shields {
        let Ok((guard, holder_transform)) = guards.get(holder.parent()) else {
            continue;
        };
        let clip = match guard.gesture() {
            None => {
                visibility.set_if_neq(Visibility::Hidden);
                continue;
            }
            Some(MissalGesture::Raising(_)) => &clips.opening,
            Some(MissalGesture::Guarding(_) | MissalGesture::Parrying(_)) => &clips.open,
            Some(MissalGesture::Lowering(_)) => &clips.closing,
        };
        // L'ouverture recommence à chaque fois que le bouclier réapparaît.
        if *visibility == Visibility::Hidden {
            animation.restart(clip);
        } else {
            animation.play(clip);
        }
        // Toujours visible, même quand le moine clignote pendant son répit.
        visibility.set_if_neq(Visibility::Visible);
        // La profondeur est comptée depuis celle du moine.
        let depth = PROJECTILE_Z - holder_transform.translation.z;
        *transform = Transform::from_translation((guard.direction() * SHIELD_OFFSET).extend(depth))
            .with_rotation(Quat::from_rotation_z(guard.direction().to_angle()));
    }
}
