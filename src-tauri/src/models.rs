use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum ProviderId {
    Codex,
    Antigravity,
    KimiCode,
    Magpie,
    Custom,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AgentStatus {
    Idle,
    Thinking,
    RunningTool,
    NeedsApproval,
    Completed,
    Error,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum DockPosition {
    TopCenter,
    TopRight,
    BottomRight,
    FreeFloat,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    Obsidian,
    Cloud,
    System,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum FullscreenBehavior {
    AutoHide,
    MiniDot,
    StayVisible,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum HorizontalAlignment {
    Center,
    Right,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum MockScenario {
    Live,
    CodexApproval,
    AntigravityLow,
    MagpieFailover,
    Sleep,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanProgress {
    pub current: u32,
    pub total: u32,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PendingApproval {
    pub approval_id: String,
    pub action_summary: String,
    pub can_respond_inline: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentSession {
    pub id: String,
    pub provider: ProviderId,
    pub display_name: String,
    pub status: AgentStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_step: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plan_progress: Option<PlanProgress>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pending_approval: Option<PendingApproval>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window_handle: Option<u64>,
    pub started_at: u64,
    pub updated_at: u64,
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum QuotaUnit {
    Percent,
    Tokens,
    Credits,
    Usd,
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum QuotaSource {
    MagpieLocal,
    LocalServer,
    LocalLog,
    OfficialApi,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuotaPool {
    pub id: String,
    pub provider: ProviderId,
    pub label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secondary_label: Option<String>,
    pub used: f64,
    pub limit: f64,
    pub unit: QuotaUnit,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reset_at: Option<u64>,
    pub burn_history: Vec<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub estimated_minutes_left: Option<u32>,
    pub source: QuotaSource,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkAuditEntry {
    pub id: String,
    pub timestamp: u64,
    pub adapter: String,
    pub method: String,
    pub domain: String,
    pub status_code: u16,
    pub bytes: u64,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MagpieRouting {
    pub active_pool: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub previous_pool: Option<String>,
    pub failover: bool,
    pub deduplicated_providers: u32,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DockSnapshot {
    pub agents: Vec<AgentSession>,
    pub quotas: Vec<QuotaPool>,
    pub network: Vec<NetworkAuditEntry>,
    pub routing: MagpieRouting,
    pub active_scenario: MockScenario,
    pub outbound_enabled: bool,
    pub mode: String,
    pub updated_at: u64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HitRegion {
    pub id: String,
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
}

impl HitRegion {
    pub fn is_valid(&self) -> bool {
        matches!(self.id.as_str(), "capsule" | "drawer")
            && self.left.is_finite()
            && self.top.is_finite()
            && self.width.is_finite()
            && self.height.is_finite()
            && self.width > 0.0
            && self.height > 0.0
            && self.width <= 460.0
            && self.height <= 650.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn region(id: &str, width: f64, height: f64) -> HitRegion {
        HitRegion {
            id: id.into(),
            left: 0.0,
            top: 0.0,
            width,
            height,
        }
    }

    #[test]
    fn accepts_known_regions_within_window() {
        assert!(region("capsule", 320.0, 38.0).is_valid());
        assert!(region("drawer", 460.0, 650.0).is_valid());
    }

    #[test]
    fn rejects_unknown_ids_and_bad_sizes() {
        assert!(!region("overlay", 10.0, 10.0).is_valid());
        assert!(!region("capsule", 0.0, 10.0).is_valid());
        assert!(!region("capsule", -5.0, 10.0).is_valid());
        assert!(!region("capsule", 461.0, 10.0).is_valid());
        assert!(!region("drawer", 100.0, 651.0).is_valid());
        assert!(!region("capsule", f64::NAN, 10.0).is_valid());
        let mut infinite = region("capsule", 10.0, 10.0);
        infinite.left = f64::INFINITY;
        assert!(!infinite.is_valid());
    }

    #[test]
    fn enums_use_frontend_wire_names() {
        assert_eq!(serde_json::to_string(&ProviderId::KimiCode).unwrap(), "\"kimi-code\"");
        assert_eq!(serde_json::to_string(&AgentStatus::NeedsApproval).unwrap(), "\"needs_approval\"");
        assert_eq!(serde_json::to_string(&DockPosition::FreeFloat).unwrap(), "\"free-float\"");
        assert_eq!(serde_json::to_string(&FullscreenBehavior::MiniDot).unwrap(), "\"mini-dot\"");
        assert_eq!(serde_json::to_string(&MockScenario::AntigravityLow).unwrap(), "\"antigravity-low\"");
        assert_eq!(serde_json::to_string(&QuotaSource::MagpieLocal).unwrap(), "\"magpie_local\"");
    }
}
