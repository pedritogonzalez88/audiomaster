use serde::{Deserialize, Serialize};

/// A commercial campaign. Spots belong to a campaign and are only eligible while
/// the campaign is active and under its hourly/daily caps.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdCampaign {
    pub id: i64,
    pub station_id: i64,
    pub name: String,
    pub advertiser: String,
    pub start_utc_ms: i64,
    pub end_utc_ms: Option<i64>,
    pub priority: i32,
    pub max_per_hour: u32,
    pub max_per_day: u32,
    pub is_active: bool,
}

impl AdCampaign {
    pub fn is_eligible(&self, now_ms: i64) -> bool {
        if !self.is_active {
            return false;
        }
        if now_ms < self.start_utc_ms {
            return false;
        }
        match self.end_utc_ms {
            Some(end) => now_ms <= end,
            None => true,
        }
    }
}

/// A spot (one audio asset) that can be scheduled inside an ad break.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdSpot {
    pub id: i64,
    pub campaign_id: i64,
    pub asset_id: i64,
    pub duration_ms: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn campaign(start: i64, end: Option<i64>, active: bool) -> AdCampaign {
        AdCampaign {
            id: 1,
            station_id: 1,
            name: "C".into(),
            advertiser: "A".into(),
            start_utc_ms: start,
            end_utc_ms: end,
            priority: 100,
            max_per_hour: 4,
            max_per_day: 20,
            is_active: active,
        }
    }

    #[test]
    fn campaign_eligibility_window() {
        let c = campaign(1000, Some(2000), true);
        assert!(!c.is_eligible(999));
        assert!(c.is_eligible(1000));
        assert!(c.is_eligible(2000));
        assert!(!c.is_eligible(2001));

        let inactive = campaign(0, None, false);
        assert!(!inactive.is_eligible(500));
    }
}
