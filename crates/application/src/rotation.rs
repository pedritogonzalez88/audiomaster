use domain::MediaAsset;
use std::collections::HashMap;

/// A rotation rule: filters + weight + separation constraints.
#[derive(Debug, Clone)]
pub struct RotationRule {
    pub category_ids: Vec<i64>,
    pub min_bpm: Option<u32>,
    pub max_bpm: Option<u32>,
    pub weight: f64,
    /// Minimum time between two airings of the same asset.
    pub separation_seconds: u64,
    /// Maximum airings of the same asset inside a rolling hour (0 = unlimited).
    pub max_per_hour: u32,
}

impl RotationRule {
    pub fn matches(&self, asset: &MediaAsset) -> bool {
        if !self.category_ids.is_empty() && !self.category_ids.contains(&asset.category_id) {
            return false;
        }
        if let Some(min) = self.min_bpm {
            if asset.bpm < min {
                return false;
            }
        }
        if let Some(max) = self.max_bpm {
            if asset.bpm > max {
                return false;
            }
        }
        true
    }
}

/// Deterministic weighted rotation. The RNG is a small LCG so tests are
/// reproducible and the engine never depends on the OS.
pub struct RotationEngine {
    rules: Vec<RotationRule>,
    state: u64,
}

impl RotationEngine {
    pub fn new(rules: Vec<RotationRule>) -> Self {
        Self {
            rules,
            state: 0x2545F4914F6CDD1D,
        }
    }

    pub fn with_seed(rules: Vec<RotationRule>, seed: u64) -> Self {
        Self { rules, state: seed }
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self
            .state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.state
    }

    /// Picks the next asset. `history` maps asset id to the last time it aired
    /// (UTC ms). `hour_counts` is the number of airings per asset in the last
    /// hour, used by `max_per_hour`.
    pub fn pick(
        &mut self,
        candidates: &[MediaAsset],
        history: &HashMap<i64, i64>,
        hour_counts: &HashMap<i64, u32>,
        now_ms: i64,
    ) -> Option<MediaAsset> {
        let mut eligible: Vec<(&MediaAsset, f64)> = Vec::new();
        for asset in candidates {
            let mut weight = 0.0_f64;
            let mut allowed = true;
            for rule in &self.rules {
                if !rule.matches(asset) {
                    continue;
                }
                if rule.separation_seconds > 0 {
                    if let Some(last) = history.get(&asset.id) {
                        let elapsed_ms = now_ms.saturating_sub(*last).max(0) as u64;
                        if elapsed_ms < rule.separation_seconds * 1000 {
                            allowed = false;
                        }
                    }
                }
                if rule.max_per_hour > 0 {
                    let count = hour_counts.get(&asset.id).copied().unwrap_or(0);
                    if count >= rule.max_per_hour {
                        allowed = false;
                    }
                }
                weight += rule.weight;
            }
            if allowed && weight > 0.0 {
                eligible.push((asset, weight));
            }
        }

        if eligible.is_empty() {
            return None;
        }

        let total: f64 = eligible.iter().map(|(_, w)| *w).sum();
        let mut roll = (self.next_u64() as f64 / u64::MAX as f64) * total;
        for (asset, weight) in &eligible {
            if roll < *weight {
                return Some((*asset).clone());
            }
            roll -= *weight;
        }
        eligible.last().map(|(asset, _)| (*asset).clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use domain::{AssetKind, CuePoints};

    fn asset(id: i64, category: i64, bpm: u32) -> MediaAsset {
        MediaAsset {
            id,
            category_id: category,
            title: format!("Track {id}"),
            artist: "A".into(),
            album: None,
            release_year: None,
            bpm,
            kind: AssetKind::Audio,
            file_path: format!("{id}.mp3"),
            checksum_sha256: format!("{id}"),
            duration_ms: 180_000,
            gain_db: 0.0,
            loudness_lufs: -23.0,
            cue_points: CuePoints::whole_file(180_000),
            play_count: 0,
            last_played_at: None,
        }
    }

    fn rule() -> RotationRule {
        RotationRule {
            category_ids: vec![1],
            min_bpm: Some(90),
            max_bpm: Some(140),
            weight: 1.0,
            separation_seconds: 0,
            max_per_hour: 0,
        }
    }

    #[test]
    fn filters_by_category_and_bpm() {
        let rule = rule();
        assert!(rule.matches(&asset(1, 1, 120)));
        assert!(!rule.matches(&asset(2, 2, 120)));
        assert!(!rule.matches(&asset(3, 1, 80)));
        assert!(!rule.matches(&asset(4, 1, 160)));
    }

    #[test]
    fn respects_separation() {
        let mut rule = rule();
        rule.separation_seconds = 300;
        let mut engine = RotationEngine::new(vec![rule]);
        let candidates = vec![asset(1, 1, 120), asset(2, 1, 120)];
        let mut history = HashMap::new();
        history.insert(1, 0);
        let now = 60_000; // 60 s after asset 1 -> still in separation
        let repeated = (0..30)
            .filter_map(|_| engine.pick(&candidates, &history, &HashMap::new(), now))
            .all(|a| a.id != 1);
        assert!(repeated, "asset 1 should be excluded during separation");
    }

    #[test]
    fn respects_max_per_hour() {
        let mut rule = rule();
        rule.max_per_hour = 1;
        let mut engine = RotationEngine::new(vec![rule]);
        let candidates = vec![asset(1, 1, 120)];
        let mut hour_counts = HashMap::new();
        hour_counts.insert(1, 1);
        assert!(engine
            .pick(&candidates, &HashMap::new(), &hour_counts, 0)
            .is_none());
    }

    #[test]
    fn returns_none_without_eligible() {
        let mut engine = RotationEngine::new(vec![rule()]);
        let candidates = vec![asset(1, 2, 120)];
        assert!(engine
            .pick(&candidates, &HashMap::new(), &HashMap::new(), 0)
            .is_none());
    }

    #[test]
    fn weighted_pick_is_deterministic_with_seed() {
        let mut rule = rule();
        rule.weight = 1.0;
        let mut a = RotationEngine::with_seed(vec![rule.clone()], 42);
        let mut b = RotationEngine::with_seed(vec![rule], 42);
        let candidates = vec![asset(1, 1, 120), asset(2, 1, 120), asset(3, 1, 120)];
        for _ in 0..20 {
            assert_eq!(
                a.pick(&candidates, &HashMap::new(), &HashMap::new(), 0)
                    .unwrap()
                    .id,
                b.pick(&candidates, &HashMap::new(), &HashMap::new(), 0)
                    .unwrap()
                    .id
            );
        }
    }
}
