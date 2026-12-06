use crate::rotation::RotationEngine;
use domain::{MediaAsset, PlaylistTemplate, SlotKind};
use std::collections::{HashMap, HashSet};

/// Materializes a playlist template into a list of assets.
///
/// Generated slots (hour markers, HTH) are reported separately by the runtime and
/// are not materialized as assets here.
#[derive(Debug, Clone, Default)]
pub struct GeneratedPlaylist {
    pub assets: Vec<MediaAsset>,
    /// Generated slots in order, as labels.
    pub generated: Vec<String>,
}

impl GeneratedPlaylist {
    pub fn total_items(&self) -> usize {
        self.assets.len() + self.generated.len()
    }
}

pub struct TemplateGenerator;

impl TemplateGenerator {
    pub fn generate(
        template: &PlaylistTemplate,
        candidates: &[MediaAsset],
        rotation: &mut RotationEngine,
        now_ms: i64,
    ) -> GeneratedPlaylist {
        let mut result = GeneratedPlaylist::default();
        let mut pool: Vec<MediaAsset> = candidates.to_vec();
        let mut selected_ids: HashSet<i64> = HashSet::new();

        for slot in &template.slots {
            if slot.kind == SlotKind::Generated {
                result
                    .generated
                    .push(slot.label.clone().unwrap_or_else(|| "GENERATED".into()));
                continue;
            }

            let mut picked = 0;
            while picked < slot.count {
                let filtered: Vec<MediaAsset> = pool
                    .iter()
                    .filter(|asset| {
                        !selected_ids.contains(&asset.id)
                            && slot
                                .category_id
                                .map(|category| asset.category_id == category)
                                .unwrap_or(true)
                    })
                    .cloned()
                    .collect();
                if filtered.is_empty() {
                    break;
                }
                match rotation.pick(&filtered, &HashMap::new(), &HashMap::new(), now_ms) {
                    Some(asset) => {
                        selected_ids.insert(asset.id);
                        // Remove from the local pool so the same asset cannot
                        // appear twice in one generated playlist.
                        pool.retain(|candidate| candidate.id != asset.id);
                        result.assets.push(asset);
                        picked += 1;
                    }
                    None => break,
                }
            }
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rotation::RotationRule;
    use domain::{AssetKind, CuePoints, PlaylistTemplate, SlotKind, TemplateSlot};

    fn asset(id: i64, category: i64) -> MediaAsset {
        MediaAsset {
            id,
            category_id: category,
            title: format!("T{id}"),
            artist: "A".into(),
            album: None,
            release_year: None,
            bpm: 120,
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
            category_ids: vec![],
            min_bpm: None,
            max_bpm: None,
            weight: 1.0,
            separation_seconds: 0,
            max_per_hour: 0,
        }
    }

    #[test]
    fn materializes_slots_by_category() {
        let template = PlaylistTemplate {
            id: 1,
            station_id: 1,
            name: "T".into(),
            slots: vec![
                TemplateSlot::music(2, Some(1)),
                TemplateSlot::ad(1),
                TemplateSlot::generated("HH:00"),
            ],
        };
        let candidates = vec![asset(1, 1), asset(2, 1), asset(3, 1), asset(4, 3)];
        let mut rotation = RotationEngine::with_seed(vec![rule()], 7);
        let result = TemplateGenerator::generate(&template, &candidates, &mut rotation, 0);
        assert_eq!(result.assets.len(), 3);
        assert_eq!(result.generated, vec!["HH:00"]);
        assert_eq!(
            result.assets.iter().filter(|a| a.category_id == 1).count(),
            2
        );
        assert_eq!(
            result.assets.iter().filter(|a| a.category_id == 3).count(),
            1
        );
    }

    #[test]
    fn avoids_duplicates_within_template() {
        let template = PlaylistTemplate {
            id: 1,
            station_id: 1,
            name: "T".into(),
            slots: vec![TemplateSlot::music(5, Some(1))],
        };
        let candidates = vec![asset(1, 1), asset(2, 1)];
        let mut rotation = RotationEngine::with_seed(vec![rule()], 7);
        let result = TemplateGenerator::generate(&template, &candidates, &mut rotation, 0);
        assert_eq!(result.assets.len(), 2);
        let mut ids: Vec<i64> = result.assets.iter().map(|a| a.id).collect();
        ids.sort();
        assert_eq!(ids, vec![1, 2]);
    }

    #[test]
    fn stops_when_category_is_exhausted() {
        let template = PlaylistTemplate {
            id: 1,
            station_id: 1,
            name: "T".into(),
            slots: vec![TemplateSlot {
                kind: SlotKind::Music,
                count: 4,
                category_id: Some(9),
                label: None,
            }],
        };
        let candidates = vec![asset(1, 1)];
        let mut rotation = RotationEngine::with_seed(vec![rule()], 7);
        let result = TemplateGenerator::generate(&template, &candidates, &mut rotation, 0);
        assert!(result.assets.is_empty());
        assert_eq!(result.total_items(), 0);
    }
}
