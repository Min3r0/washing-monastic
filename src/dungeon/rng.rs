//! Générateur de nombres pseudo-aléatoires à graine.
//!
//! Même graine = même suite de nombres, sur toutes les machines : c'est ce qui
//! rend un étage « partageable ». On utilise l'algorithme `SplitMix64`, très
//! court et bien connu, plutôt qu'une crate dont la suite pourrait changer
//! d'une version à l'autre.

/// Tirage de nombres pseudo-aléatoires, entièrement déterminé par sa graine.
#[derive(Debug, Clone)]
pub(super) struct SeededRng {
    state: u64,
}

impl SeededRng {
    /// Un générateur qui démarre à `seed`.
    pub(super) fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    /// Le prochain nombre de la suite (`SplitMix64`).
    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Un entier entre `min` et `max` inclus.
    pub(super) fn range(&mut self, min: u32, max: u32) -> u32 {
        if max <= min {
            return min;
        }
        let span = u64::from(max - min) + 1;
        // Le reste d'une division par `span` est toujours plus petit que `span`,
        // qui tient dans un u32 + 1 : la conversion ne peut pas échouer.
        let offset = u32::try_from(self.next_u64() % span).unwrap_or(0);
        min + offset
    }

    /// Un index au hasard dans une liste de `len` éléments (`len` > 0).
    pub(super) fn index(&mut self, len: usize) -> usize {
        let max = u32::try_from(len.saturating_sub(1)).unwrap_or(u32::MAX);
        usize::try_from(self.range(0, max)).unwrap_or(0)
    }

    /// Un nombre à virgule entre `min` et `max`.
    pub(super) fn range_f32(&mut self, min: f32, max: f32) -> f32 {
        // 24 bits : exactement la précision d'un f32 entre 0 et 1.
        let bits = u32::try_from(self.next_u64() >> 40).unwrap_or(0);
        #[expect(
            clippy::cast_precision_loss,
            reason = "un nombre sur 24 bits tient exactement dans un f32"
        )]
        let unit = bits as f32 / (1 << 24) as f32;
        min + (max - min) * unit
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_gives_same_numbers() {
        let mut first = SeededRng::new(42);
        let mut second = SeededRng::new(42);
        for _ in 0..100 {
            assert_eq!(first.next_u64(), second.next_u64());
        }
    }

    #[test]
    fn different_seeds_give_different_numbers() {
        let mut first = SeededRng::new(1);
        let mut second = SeededRng::new(2);
        assert_ne!(first.next_u64(), second.next_u64());
    }

    #[test]
    fn range_stays_within_bounds_and_reaches_them() {
        let mut rng = SeededRng::new(7);
        let values: Vec<u32> = (0..1000).map(|_| rng.range(5, 8)).collect();
        assert!(values.iter().all(|v| (5..=8).contains(v)));
        assert!(values.contains(&5));
        assert!(values.contains(&8));
    }

    #[test]
    fn range_f32_stays_within_bounds() {
        let mut rng = SeededRng::new(7);
        for _ in 0..1000 {
            let value = rng.range_f32(-2.0, 3.0);
            assert!((-2.0..3.0).contains(&value));
        }
    }
}
