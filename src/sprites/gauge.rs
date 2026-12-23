//! Jauges de l'interface (barres de vie) : une planche dont chaque image
//! montre un niveau, de pleine à vide.

use bevy::prelude::*;

use super::{Clip, UI_SCALE};

impl Clip {
    /// La jauge pleine, pour l'interface.
    #[must_use]
    pub fn ui_node(&self) -> impl Bundle + use<> {
        let size = self.frame_size() * UI_SCALE;
        (
            Node {
                width: Val::Px(size.x),
                height: Val::Px(size.y),
                ..default()
            },
            self.ui_image(),
        )
    }

    /// L'image de la jauge pleine, sans sa taille : pour changer l'image d'un
    /// nœud déjà en place.
    #[must_use]
    pub fn ui_image(&self) -> ImageNode {
        ImageNode {
            image: self.image().clone(),
            texture_atlas: Some(self.atlas(0)),
            image_mode: NodeImageMode::Stretch,
            ..default()
        }
    }

    /// Règle `image` sur le niveau `fraction` de la jauge (de 0, vide, à 1, pleine).
    pub fn show_gauge(&self, image: &mut ImageNode, fraction: f32) {
        let level = gauge_frame(fraction, self.frame_count());
        if let Some(atlas) = &mut image.texture_atlas {
            atlas.index = level;
        }
    }
}

/// L'image d'une jauge de `frame_count` images qui montre le niveau `fraction`.
///
/// La première image est pleine, la dernière est vide. La jauge n'est montrée
/// vide que s'il ne reste vraiment rien.
fn gauge_frame(fraction: f32, frame_count: usize) -> usize {
    let last = frame_count.saturating_sub(1);
    // L'image la plus vide dont le niveau couvre encore ce qui reste.
    (0..=last)
        .rev()
        .find(|&index| level_of(index, last) >= fraction - LEVEL_TOLERANCE)
        .unwrap_or(0)
}

/// Marge pour les arrondis des nombres à virgule.
const LEVEL_TOLERANCE: f32 = 1e-3;

/// Niveau montré par l'image `index`, de 1 (la première) à 0 (la dernière).
fn level_of(index: usize, last: usize) -> f32 {
    let as_float = |n: usize| f32::from(u16::try_from(n).unwrap_or(u16::MAX));
    if last == 0 {
        1.0
    } else {
        1.0 - as_float(index) / as_float(last)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_gauge_shows_the_first_frame_and_an_empty_one_the_last() {
        assert_eq!(gauge_frame(1.0, 7), 0);
        assert_eq!(gauge_frame(0.0, 7), 6);
    }

    #[test]
    fn each_lost_point_moves_one_frame() {
        for lost in 0..=6_u16 {
            let fraction = 1.0 - f32::from(lost) / 6.0;
            assert_eq!(gauge_frame(fraction, 7), usize::from(lost));
        }
    }

    #[test]
    fn a_nearly_dead_boss_still_shows_some_life() {
        assert_eq!(gauge_frame(0.01, 21), 19);
    }

    #[test]
    fn a_gauge_without_frames_is_harmless() {
        assert_eq!(gauge_frame(0.5, 0), 0);
    }
}
