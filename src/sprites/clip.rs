//! Une animation prête à jouer : sa planche et la durée de ses images.

use std::sync::Arc;

use bevy::prelude::*;
use bevy::sprite::Anchor;

use super::manifest::ClipManifest;

/// Une animation : sa planche, le découpage de ses images et leur durée.
///
/// Se copie sans coût : l'image et les durées sont partagées.
#[derive(Debug, Clone, Default)]
pub struct Clip {
    image: Handle<Image>,
    layout: Handle<TextureAtlasLayout>,
    timeline: Arc<Timeline>,
    frame_size: Vec2,
    /// Le pixel de l'image (depuis le coin haut gauche) posé sur la position
    /// de l'entité.
    pivot: Vec2,
}

/// Quand chaque image de l'animation se termine, en secondes.
#[derive(Debug, Default, PartialEq)]
struct Timeline {
    frame_ends: Vec<f32>,
    looping: bool,
}

impl Timeline {
    fn new(durations_ms: &[u16], looping: bool) -> Self {
        let frame_ends = durations_ms
            .iter()
            .scan(0.0, |end, duration| {
                *end += f32::from(*duration) / 1000.0;
                Some(*end)
            })
            .collect();
        Self {
            frame_ends,
            looping,
        }
    }

    fn duration(&self) -> f32 {
        self.frame_ends.last().copied().unwrap_or(0.0)
    }

    /// L'image affichée après `elapsed` secondes. Une animation qui ne
    /// boucle pas reste sur sa dernière image.
    fn frame_at(&self, elapsed: f32) -> usize {
        let duration = self.duration();
        let time = if self.looping && duration > 0.0 {
            elapsed.rem_euclid(duration)
        } else {
            elapsed
        };
        let last = self.frame_ends.len().saturating_sub(1);
        self.frame_ends
            .partition_point(|end| *end <= time)
            .min(last)
    }

    /// Le moment où l'image `frame` apparaît.
    fn start_of(&self, frame: usize) -> f32 {
        frame
            .checked_sub(1)
            .and_then(|previous| self.frame_ends.get(previous))
            .copied()
            .unwrap_or(0.0)
    }
}

impl Clip {
    /// L'animation décrite par `manifest`, tenue par le coin de ses images.
    pub(super) fn from_sheet(
        manifest: &ClipManifest,
        image: Handle<Image>,
        layout: Handle<TextureAtlasLayout>,
    ) -> Self {
        Self {
            image,
            layout,
            timeline: Arc::new(Timeline::new(
                &manifest.frame_durations_ms,
                manifest.looping,
            )),
            frame_size: Vec2::new(manifest.frame_width.into(), manifest.frame_height.into()),
            pivot: Vec2::ZERO,
        }
    }

    /// Durée d'un passage de l'animation, en secondes.
    #[must_use]
    pub fn duration(&self) -> f32 {
        self.timeline.duration()
    }

    /// Le moment où l'image `frame` apparaît, en secondes.
    #[must_use]
    pub fn start_of(&self, frame: usize) -> f32 {
        self.timeline.start_of(frame)
    }

    /// Vrai si l'animation recommence sans fin.
    #[must_use]
    pub fn is_looping(&self) -> bool {
        self.timeline.looping
    }

    /// Vrai si les deux animations viennent de la même planche.
    #[must_use]
    pub fn is_same(&self, other: &Self) -> bool {
        self.image == other.image
    }

    /// La même animation, tenue par le pixel `pivot` de ses images.
    #[must_use]
    pub fn with_pivot(mut self, pivot: Vec2) -> Self {
        self.pivot = pivot;
        self
    }

    /// La même animation, tenue par le milieu du bas de ses images : pour un
    /// objet posé au sol.
    #[must_use]
    pub fn standing(self) -> Self {
        let foot = Vec2::new(self.frame_size.x / 2.0, self.frame_size.y);
        self.with_pivot(foot)
    }

    pub(super) fn frame_at(&self, elapsed: f32) -> usize {
        self.timeline.frame_at(elapsed)
    }

    pub(super) fn frame_count(&self) -> usize {
        self.timeline.frame_ends.len()
    }

    pub(super) fn frame_size(&self) -> Vec2 {
        self.frame_size
    }

    pub(super) fn image(&self) -> &Handle<Image> {
        &self.image
    }

    pub(super) fn atlas(&self, index: usize) -> TextureAtlas {
        TextureAtlas {
            layout: self.layout.clone(),
            index,
        }
    }

    /// Point d'ancrage pour Bevy : 0 au centre de l'image, ±0,5 aux bords.
    pub(super) fn anchor(&self, mirrored: bool) -> Anchor {
        if self.frame_size.cmple(Vec2::ZERO).any() {
            return Anchor::CENTER;
        }
        let ratio = self.pivot / self.frame_size;
        let x = ratio.x - 0.5;
        Anchor(Vec2::new(if mirrored { -x } else { x }, 0.5 - ratio.y))
    }
}

#[cfg(test)]
impl Clip {
    /// Une animation sans image, pour les tests.
    pub(super) fn for_tests(durations_ms: &[u16], looping: bool) -> Self {
        Self {
            timeline: Arc::new(Timeline::new(durations_ms, looping)),
            frame_size: Vec2::new(100.0, 200.0),
            pivot: Vec2::new(70.0, 150.0),
            ..default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_frame_lasts_its_own_duration() {
        let timeline = Timeline::new(&[100, 50, 200], false);
        assert_eq!(timeline.frame_at(0.0), 0);
        assert_eq!(timeline.frame_at(0.12), 1);
        assert_eq!(timeline.frame_at(0.2), 2);
        assert!((timeline.duration() - 0.35).abs() < 1e-6);
        assert!((timeline.start_of(2) - 0.15).abs() < 1e-6);
    }

    #[test]
    fn a_single_pass_ends_on_its_last_frame() {
        assert_eq!(Timeline::new(&[100, 100], false).frame_at(9.0), 1);
    }

    #[test]
    fn a_loop_starts_over() {
        assert_eq!(Timeline::new(&[100, 100], true).frame_at(0.25), 0);
    }

    #[test]
    fn an_empty_timeline_shows_the_first_frame() {
        assert_eq!(Timeline::default().frame_at(1.0), 0);
    }

    #[test]
    fn mirroring_mirrors_the_pivot_too() {
        let clip = Clip::for_tests(&[100], false);
        let anchor = clip.anchor(false).as_vec();
        let mirrored = clip.anchor(true).as_vec();
        assert!(anchor.distance(Vec2::new(0.2, -0.25)) < 1e-6);
        assert!(mirrored.distance(Vec2::new(-0.2, -0.25)) < 1e-6);
    }
}
