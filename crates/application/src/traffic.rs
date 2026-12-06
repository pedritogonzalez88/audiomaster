use domain::{AdCampaign, AdSpot};
use std::collections::HashMap;

/// Compiles an ad break from active campaigns, respecting hourly/daily caps and
/// priority. Deterministic and side-effect free so it can be unit-tested.
pub struct TrafficPlanner;

#[derive(Debug, Default)]
pub struct TrafficContext {
    /// Airings per campaign in the rolling hour.
    pub hour_counts: HashMap<i64, u32>,
    /// Airings per campaign in the current day.
    pub day_counts: HashMap<i64, u32>,
}

impl TrafficPlanner {
    /// Returns up to `max_spots` spots, ordered by campaign priority (highest
    /// first) and then by spot id.
    pub fn compile_break(
        campaigns: &[AdCampaign],
        spots: &[AdSpot],
        context: &TrafficContext,
        now_ms: i64,
        max_spots: usize,
    ) -> Vec<AdSpot> {
        let mut active: Vec<&AdCampaign> = campaigns
            .iter()
            .filter(|campaign| {
                if !campaign.is_eligible(now_ms) {
                    return false;
                }
                let hour = context.hour_counts.get(&campaign.id).copied().unwrap_or(0);
                let day = context.day_counts.get(&campaign.id).copied().unwrap_or(0);
                (campaign.max_per_hour == 0 || hour < campaign.max_per_hour)
                    && (campaign.max_per_day == 0 || day < campaign.max_per_day)
            })
            .collect();

        active.sort_by(|a, b| b.priority.cmp(&a.priority).then(a.id.cmp(&b.id)));

        let mut result = Vec::new();
        for campaign in active {
            let mut campaign_spots: Vec<&AdSpot> = spots
                .iter()
                .filter(|spot| spot.campaign_id == campaign.id)
                .collect();
            campaign_spots.sort_by_key(|spot| spot.id);
            for spot in campaign_spots {
                if result.len() >= max_spots {
                    return result;
                }
                result.push(spot.clone());
            }
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn campaign(id: i64, priority: i32, max_hour: u32) -> AdCampaign {
        AdCampaign {
            id,
            station_id: 1,
            name: format!("C{id}"),
            advertiser: "A".into(),
            start_utc_ms: 0,
            end_utc_ms: None,
            priority,
            max_per_hour: max_hour,
            max_per_day: 0,
            is_active: true,
        }
    }

    fn spot(id: i64, campaign_id: i64) -> AdSpot {
        AdSpot {
            id,
            campaign_id,
            asset_id: 100 + id,
            duration_ms: 30_000,
        }
    }

    #[test]
    fn orders_by_priority() {
        let campaigns = vec![campaign(1, 10, 0), campaign(2, 100, 0)];
        let spots = vec![spot(1, 1), spot(2, 2), spot(3, 1)];
        let result =
            TrafficPlanner::compile_break(&campaigns, &spots, &TrafficContext::default(), 0, 10);
        assert_eq!(result[0].campaign_id, 2);
        assert_eq!(result[1].campaign_id, 1);
    }

    #[test]
    fn respects_max_per_hour() {
        let campaigns = vec![campaign(1, 10, 1), campaign(2, 5, 0)];
        let spots = vec![spot(1, 1), spot(2, 2)];
        let mut context = TrafficContext::default();
        context.hour_counts.insert(1, 1);
        let result = TrafficPlanner::compile_break(&campaigns, &spots, &context, 0, 10);
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].campaign_id, 2);
    }

    #[test]
    fn respects_max_spots() {
        let campaigns = vec![campaign(1, 10, 0)];
        let spots = vec![spot(1, 1), spot(2, 1), spot(3, 1)];
        let result =
            TrafficPlanner::compile_break(&campaigns, &spots, &TrafficContext::default(), 0, 2);
        assert_eq!(result.len(), 2);
    }

    #[test]
    fn excludes_expired_campaigns() {
        let mut old = campaign(1, 10, 0);
        old.end_utc_ms = Some(1000);
        let campaigns = vec![old, campaign(2, 5, 0)];
        let spots = vec![spot(1, 1), spot(2, 2)];
        let result =
            TrafficPlanner::compile_break(&campaigns, &spots, &TrafficContext::default(), 2000, 10);
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].campaign_id, 2);
    }

    #[test]
    fn empty_when_no_campaigns() {
        let result =
            TrafficPlanner::compile_break(&[], &[spot(1, 1)], &TrafficContext::default(), 0, 10);
        assert!(result.is_empty());
    }
}
