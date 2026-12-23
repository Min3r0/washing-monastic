//! Apparence du tireur : ses animations, et laquelle jouer selon ce qu'il fait.

use bevy::prelude::*;

use super::{BODY_HEIGHT, DISTANCE_RANGE, FIRE_INTERVAL, Shooter, has_clear_shot};
use crate::combat::{Health, Stunned};
use crate::enemies::steering::keep_distance;
use crate::enemies::{Emerging, Enemy, faces_right, player_position};
use crate::obstacles::Obstacles;
use crate::player::Player;
use crate::sprites::{
    Clip, ClipLoader, EFFECTS, Pivot, SHADOW_IMAGE, SheetSource, SpriteAnimation, sheet_source,
};

/// L'image de l'animation de tir où le maléfice quitte la main.
const RELEASE_FRAME: usize = 4;
/// Le cœur de la boule dans les images du maléfice (le reste est sa traînée).
const CURSE_PIVOT: Vec2 = Vec2::new(33.0, 15.0);

const SHEETS: SheetSource = sheet_source!("personnages/tireur", "tireur.json");

/// Les animations partagées par tous les tireurs et leurs maléfices.
#[derive(Resource)]
pub(in crate::enemies) struct ShooterAssets {
    pub(super) arrival: Clip,
    idle: Clip,
    walk: Clip,
    cast: Clip,
    hurt: Clip,
    pub(super) death: Clip,
    pub(super) shadow: Handle<Image>,
    pub(super) curse: Clip,
    pub(super) curse_impact: Clip,
}

impl FromWorld for ShooterAssets {
    fn from_world(world: &mut World) -> Self {
        let mut loader = ClipLoader::new(world);
        let clips = loader.load(SHEETS, Pivot::AboveGround(BODY_HEIGHT));
        let effects = loader.load(EFFECTS, Pivot::Center);
        Self {
            arrival: clips.clip("apparition"),
            idle: clips.clip("idle"),
            walk: clips.clip("marche"),
            cast: clips.clip("tir"),
            hurt: clips.clip("degats"),
            death: clips.clip("mort"),
            shadow: loader.image(SHADOW_IMAGE),
            curse: effects.clip("malefice-tireur").with_pivot(CURSE_PIVOT),
            curse_impact: effects.clip("impact-tireur"),
        }
    }
}

/// Choisit l'animation de chaque tireur : il incante juste avant de tirer,
/// sinon il marche ou il attend.
pub(super) fn animate_shooters(
    assets: Res<ShooterAssets>,
    obstacles: Res<Obstacles>,
    players: Query<&Transform, (With<Player>, Without<Enemy>)>,
    mut shooters: Query<
        (
            &Shooter,
            &Transform,
            Ref<Health>,
            Has<Stunned>,
            &mut SpriteAnimation,
        ),
        Without<Emerging>,
    >,
) {
    let target = player_position(&players);
    for (shooter, transform, health, is_stunned, mut animation) in &mut shooters {
        let Some(to_player) = target.map(|t| t - transform.translation.truncate()) else {
            animation.play(&assets.idle);
            continue;
        };
        animation.set_mirrored(faces_right(to_player));
        let position = transform.translation.truncate();
        let monk = position + to_player;
        let in_range = has_clear_shot(position, monk, &obstacles);
        if health.is_changed() && health.fraction() < 1.0 {
            animation.restart(&assets.hurt);
        } else if animation.is_busy_with(&assets.hurt) {
            // Il finit de grimacer avant de reprendre son geste.
        } else if is_stunned {
            animation.play(&assets.idle);
        } else if let Some(progress) = cast_progress(shooter.cooldown, in_range, &assets.cast) {
            if !animation.is_busy_with(&assets.cast) {
                animation.play_from(&assets.cast, progress);
            }
        } else {
            let moving = keep_distance(position, monk, DISTANCE_RANGE, &obstacles).is_some();
            animation.play(if moving { &assets.walk } else { &assets.idle });
        }
    }
}

/// Où en est l'animation de tir, en secondes, d'après le temps restant avant
/// le prochain maléfice : elle commence avant le tir et finit après.
/// `None` quand le tireur n'est pas en train d'incanter.
fn cast_progress(cooldown: f32, in_range: bool, cast: &Clip) -> Option<f32> {
    let release = cast.start_of(RELEASE_FRAME);
    let since_last_shot = FIRE_INTERVAL - cooldown;
    if in_range && cooldown <= release {
        Some(release - cooldown)
    } else if since_last_shot < cast.duration() - release {
        Some(release + since_last_shot)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sprites::init_sprite_assets;

    #[test]
    fn the_curse_leaves_the_hand_when_the_shot_is_fired() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()));
        init_sprite_assets(&mut app);
        app.init_resource::<ShooterAssets>();
        let cast = &app.world().resource::<ShooterAssets>().cast;
        let release = cast.start_of(RELEASE_FRAME);

        // Juste avant et juste après le tir, l'animation est au même endroit.
        let before = cast_progress(0.0, true, cast);
        let after = cast_progress(FIRE_INTERVAL, true, cast);
        assert_eq!(before, Some(release));
        assert_eq!(after, Some(release));
        // Entre deux tirs, ou trop loin du moine, il n'incante pas.
        assert_eq!(cast_progress(FIRE_INTERVAL / 2.0, true, cast), None);
        assert_eq!(cast_progress(0.0, false, cast), None);
    }
}
