//! Effets : une animation jouée une seule fois, puis l'entité disparaît
//! (impacts, chute d'un ennemi, purification…).

use bevy::prelude::*;

use super::SpriteAnimation;
use crate::run::RunScoped;

/// Une entité retirée du jeu à la fin de son animation.
#[derive(Component, Debug, Default)]
#[require(RunScoped)]
pub struct OneShotEffect;

/// Joue `animation` une fois à `position`.
#[must_use]
pub fn one_shot_effect(animation: SpriteAnimation, position: Vec3) -> impl Bundle {
    (
        OneShotEffect,
        animation,
        Transform::from_translation(position),
    )
}

pub(super) fn remove_finished_effects(
    mut commands: Commands,
    effects: Query<(Entity, &SpriteAnimation), With<OneShotEffect>>,
) {
    for (entity, animation) in &effects {
        if animation.has_played_once() {
            commands.entity(entity).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;

    use super::*;
    use crate::sprites::{Clip, SpritesPlugin};

    #[test]
    fn an_effect_disappears_once_played() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, SpritesPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                100,
            )));
        app.update(); // Image de démarrage : le temps n'avance pas encore.
        let clip = Clip::for_tests(&[150], false);
        let effect = app
            .world_mut()
            .spawn(one_shot_effect(SpriteAnimation::new(&clip), Vec3::ZERO))
            .id();

        app.update();
        assert!(app.world().get_entity(effect).is_ok());

        app.update();
        app.update();
        assert!(app.world().get_entity(effect).is_err());
    }
}
