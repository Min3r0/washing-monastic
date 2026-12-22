//! Éclat rouge : une entité blessée rougit un court instant, pour que le
//! joueur voie que son coup a porté.
//!
//! Sert au boss, dont les gestes ne doivent pas être coupés à chaque coup :
//! les autres ennemis ont une vraie animation de blessure.

use bevy::prelude::*;

use super::{CombatSet, Health};

/// Fait rougir les entités blessées qui portent un [`HurtFlash`].
pub(super) struct FlashPlugin;

impl Plugin for FlashPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            flash_hurt_entities
                .after(CombatSet::ResolveHits)
                .before(CombatSet::Cleanup),
        );
    }
}

/// Une entité qui rougit quand elle perd de la vie.
#[derive(Component, Debug, Default, Clone, Copy, PartialEq)]
pub struct HurtFlash {
    /// Temps d'éclat restant, en secondes.
    remaining: f32,
}

/// Durée de l'éclat, en secondes.
const FLASH_DURATION: f32 = 0.05;
/// Teinte de l'éclat : le vert et le bleu sont un peu affaiblis.
const FLASH_COLOR: Color = Color::srgb(1.0, 0.65, 0.6);

fn flash_hurt_entities(
    time: Res<Time>,
    mut entities: Query<(&mut HurtFlash, &mut Sprite, Ref<Health>)>,
) {
    for (mut flash, mut sprite, health) in &mut entities {
        if health.is_changed() && health.fraction() < 1.0 {
            flash.remaining = FLASH_DURATION;
            sprite.color = FLASH_COLOR;
        } else if flash.remaining > 0.0 {
            flash.remaining -= time.delta_secs();
            if flash.remaining <= 0.0 {
                sprite.color = Color::WHITE;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;

    use super::*;

    fn color_of(app: &App, entity: Entity) -> Option<Color> {
        app.world().get::<Sprite>(entity).map(|sprite| sprite.color)
    }

    #[test]
    fn a_wound_reddens_the_sprite_for_a_moment() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, FlashPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                100,
            )));
        let entity = app
            .world_mut()
            .spawn((HurtFlash::default(), Sprite::default(), Health::new(3.0)))
            .id();
        app.update();
        assert_eq!(color_of(&app, entity), Some(Color::WHITE), "pas blessé");

        if let Some(mut health) = app.world_mut().get_mut::<Health>(entity) {
            health.take_damage(1.0);
        }
        app.update();
        assert_eq!(color_of(&app, entity), Some(FLASH_COLOR));

        app.update();
        app.update();
        assert_eq!(color_of(&app, entity), Some(Color::WHITE));
    }
}
