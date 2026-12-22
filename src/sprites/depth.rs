//! Ordre d'affichage : en vue 3/4, ce qui est plus bas à l'écran est plus
//! près de nous, donc dessiné devant.
//!
//! Profondeurs (`z`) utilisées dans le jeu, du fond vers l'avant :
//! le décor plat (sols, murs) sous -2, les ombres, les personnages et le
//! mobilier entre -1 et 1 selon leur `y`, puis les constantes ci-dessous.

use bevy::prelude::*;

/// Les marques au sol (sceaux, purification) : sur les dalles, sous les pieds.
pub const GROUND_EFFECT_Z: f32 = -1.5;
/// Le mur du bas d'une salle passe devant les personnages : il cache leurs pieds.
pub const FRONT_WALL_Z: f32 = 1.0;
/// Les projectiles sont dessinés par-dessus les personnages.
pub const PROJECTILE_Z: f32 = 1.1;
/// Les impacts passent par-dessus tout le reste.
pub const EFFECT_Z: f32 = 1.2;

/// Écart de profondeur par pixel vers le bas. Un étage s'étend à moins de
/// 8000 pixels du départ : les personnages restent entre -1 et 1.
const DEPTH_PER_PIXEL: f32 = 0.0001;
/// L'ombre passe sous tous les personnages proches, mais reste sur le sol.
const SHADOW_DEPTH: f32 = -0.5;

/// Une entité rangée en profondeur selon l'endroit où elle touche le sol.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct DepthSorted {
    /// Hauteur du centre du corps au-dessus des pieds, en pixels.
    pub body_height: f32,
}

/// Profondeur d'un objet posé au sol à la hauteur `ground_y`.
#[must_use]
pub fn depth_of_ground(ground_y: f32) -> f32 {
    -ground_y * DEPTH_PER_PIXEL
}

/// L'ombre d'un personnage, à ajouter comme enfant. `scale` l'agrandit pour
/// les gros personnages.
#[must_use]
pub fn body_shadow(image: Handle<Image>, body_height: f32, scale: f32) -> impl Bundle {
    (
        Sprite::from_image(image),
        Transform::from_xyz(0.0, -body_height, SHADOW_DEPTH)
            .with_scale(Vec3::new(scale, scale, 1.0)),
    )
}

pub(super) fn sort_by_depth(mut bodies: Query<(&DepthSorted, &mut Transform)>) {
    for (sorted, mut transform) in &mut bodies {
        let depth = depth_of_ground(transform.translation.y - sorted.body_height);
        // On ne touche au Transform que s'il faut : Bevy repère les changements.
        if (transform.translation.z - depth).abs() > f32::EPSILON {
            transform.translation.z = depth;
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use super::*;

    #[test]
    fn what_stands_lower_is_drawn_in_front() {
        assert!(depth_of_ground(-10.0) > depth_of_ground(10.0));
    }

    #[test]
    fn bodies_stay_behind_the_front_walls_on_the_whole_floor() {
        assert!(depth_of_ground(-8000.0) < FRONT_WALL_Z);
    }

    #[test]
    fn a_tall_body_is_sorted_by_its_feet() {
        let mut world = World::new();
        let spawn = |world: &mut World, y: f32, body_height: f32| {
            world
                .spawn((
                    DepthSorted { body_height },
                    Transform::from_xyz(0.0, y, 0.0),
                ))
                .id()
        };
        // Le grand a le centre plus haut, mais les pieds plus bas : il est devant.
        let tall = spawn(&mut world, 110.0, 70.0);
        let small = spawn(&mut world, 100.0, 45.0);

        world
            .run_system_once(sort_by_depth)
            .expect("le tri n'a besoin de rien d'autre");

        let depth = |entity| world.get::<Transform>(entity).map(|t| t.translation.z);
        assert!(depth(tall) > depth(small));
    }
}
