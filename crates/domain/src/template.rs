use serde::{Deserialize, Serialize};

/// The kind of item a template slot requests.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SlotKind {
    Music,
    Jingle,
    Ad,
    Generated,
}

/// One slot in a playlist template.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TemplateSlot {
    pub kind: SlotKind,
    /// Number of items to materialize for this slot.
    pub count: u32,
    /// Optional category filter (e.g. 1 = MUSIC, 3 = AD).
    pub category_id: Option<i64>,
    /// Label for generated segments (hour marker, HTH...).
    pub label: Option<String>,
}

impl TemplateSlot {
    pub fn music(count: u32, category_id: Option<i64>) -> Self {
        Self {
            kind: SlotKind::Music,
            count,
            category_id,
            label: None,
        }
    }

    pub fn jingle(count: u32) -> Self {
        Self {
            kind: SlotKind::Jingle,
            count,
            category_id: Some(2),
            label: None,
        }
    }

    pub fn ad(count: u32) -> Self {
        Self {
            kind: SlotKind::Ad,
            count,
            category_id: Some(3),
            label: None,
        }
    }

    pub fn generated(label: impl Into<String>) -> Self {
        Self {
            kind: SlotKind::Generated,
            count: 1,
            category_id: None,
            label: Some(label.into()),
        }
    }
}

/// A playlist template: an ordered list of slots that generates a playlist.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaylistTemplate {
    pub id: i64,
    pub station_id: i64,
    pub name: String,
    pub slots: Vec<TemplateSlot>,
}

impl PlaylistTemplate {
    pub fn total_slots(&self) -> u32 {
        self.slots.iter().map(|slot| slot.count).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slot_constructors() {
        assert_eq!(TemplateSlot::music(3, Some(1)).count, 3);
        assert_eq!(TemplateSlot::jingle(1).category_id, Some(2));
        assert_eq!(TemplateSlot::ad(2).category_id, Some(3));
        assert_eq!(
            TemplateSlot::generated("HH:00").label.as_deref(),
            Some("HH:00")
        );
    }

    #[test]
    fn template_total_slots() {
        let template = PlaylistTemplate {
            id: 1,
            station_id: 1,
            name: "Morning".into(),
            slots: vec![
                TemplateSlot::music(3, Some(1)),
                TemplateSlot::jingle(1),
                TemplateSlot::music(2, Some(1)),
                TemplateSlot::ad(2),
            ],
        };
        assert_eq!(template.total_slots(), 8);
    }
}
