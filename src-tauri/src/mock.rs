use std::time::{SystemTime, UNIX_EPOCH};

use crate::models::{
    AgentSession, AgentStatus, DockSnapshot, MagpieRouting, MockScenario, PendingApproval,
    PlanProgress, ProviderId, QuotaPool, QuotaSource, QuotaUnit,
};

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

fn agent(
    id: &str,
    provider: ProviderId,
    display_name: &str,
    status: AgentStatus,
    step: &str,
    progress: Option<(u32, u32)>,
    timestamp: u64,
) -> AgentSession {
    AgentSession {
        id: id.to_owned(),
        provider,
        display_name: display_name.to_owned(),
        status,
        current_step: Some(step.to_owned()),
        plan_progress: progress.map(|(current, total)| PlanProgress { current, total }),
        pending_approval: None,
        window_handle: None,
        started_at: timestamp.saturating_sub(94_000),
        updated_at: timestamp,
    }
}

fn quota(
    id: &str,
    provider: ProviderId,
    label: &str,
    used: f64,
    reset_at: u64,
    source: QuotaSource,
    history: [f64; 12],
) -> QuotaPool {
    QuotaPool {
        id: id.to_owned(),
        provider,
        label: label.to_owned(),
        secondary_label: None,
        used,
        limit: 100.0,
        unit: QuotaUnit::Percent,
        reset_at: Some(reset_at),
        burn_history: history.to_vec(),
        estimated_minutes_left: None,
        source,
    }
}

fn quotas(timestamp: u64) -> Vec<QuotaPool> {
    let mut magpie = quota(
        "magpie-daily",
        ProviderId::Magpie,
        "Magpie · Daily Coding",
        63.0,
        timestamp + 3_180_000,
        QuotaSource::MagpieLocal,
        [
            38.0, 41.0, 44.0, 46.0, 50.0, 52.0, 54.0, 57.0, 59.0, 60.0, 62.0, 63.0,
        ],
    );
    magpie.secondary_label = Some("2 providers deduplicated".to_owned());
    magpie.estimated_minutes_left = Some(45);

    let mut sprint = quota(
        "antigravity-5h",
        ProviderId::Antigravity,
        "Antigravity · 5h Sprint",
        36.0,
        timestamp + 7_260_000,
        QuotaSource::LocalServer,
        [
            12.0, 15.0, 17.0, 19.0, 21.0, 24.0, 27.0, 29.0, 31.0, 33.0, 35.0, 36.0,
        ],
    );
    sprint.secondary_label = Some("5 小时冲刺池".to_owned());

    let mut weekly = quota(
        "antigravity-7d",
        ProviderId::Antigravity,
        "Antigravity · 7d Weekly",
        22.0,
        timestamp + 313_200_000,
        QuotaSource::LocalServer,
        [
            9.0, 10.0, 11.0, 12.0, 14.0, 15.0, 16.0, 18.0, 19.0, 20.0, 21.0, 22.0,
        ],
    );
    weekly.secondary_label = Some("7 天周基线".to_owned());

    vec![magpie, sprint, weekly]
}

pub fn snapshot(scenario: MockScenario) -> DockSnapshot {
    let timestamp = now();
    let mut agents = vec![
        agent(
            "codex-local",
            ProviderId::Codex,
            "Codex",
            AgentStatus::RunningTool,
            "Running focused build checks",
            Some((3, 7)),
            timestamp,
        ),
        agent(
            "antigravity-local",
            ProviderId::Antigravity,
            "Antigravity",
            AgentStatus::Thinking,
            "Reviewing local project context",
            Some((1, 4)),
            timestamp,
        ),
        agent(
            "kimi-local",
            ProviderId::KimiCode,
            "Kimi Code",
            AgentStatus::Completed,
            "Finished sanitized local summary",
            Some((4, 4)),
            timestamp,
        ),
        agent(
            "custom-local",
            ProviderId::Custom,
            "Custom Webhook",
            AgentStatus::Idle,
            "Local webhook simulator ready",
            None,
            timestamp,
        ),
    ];
    let mut quotas = quotas(timestamp);
    let mut routing = MagpieRouting {
        active_pool: "Pool A · Kimi".to_owned(),
        previous_pool: None,
        failover: false,
        deduplicated_providers: 2,
    };

    match scenario {
        MockScenario::Live => {}
        MockScenario::CodexApproval => {
            agents[0].status = AgentStatus::NeedsApproval;
            agents[0].current_step = Some("Waiting for local approval".to_owned());
            agents[0].pending_approval = Some(PendingApproval {
                approval_id: "mock-codex-approval".to_owned(),
                action_summary: "允许执行本地软件包脚本？· 模拟".to_owned(),
                can_respond_inline: true,
            });
        }
        MockScenario::AntigravityLow => {
            quotas[1].used = 88.0;
            quotas[1].estimated_minutes_left = Some(18);
            quotas[1].secondary_label = Some("低于 15% · 需要关注".to_owned());
            agents[1].status = AgentStatus::RunningTool;
            agents[1].current_step = Some("Working with guarded quota".to_owned());
        }
        MockScenario::MagpieFailover => {
            routing.active_pool = "Pool B · Codex".to_owned();
            routing.previous_pool = Some("Pool A · Kimi".to_owned());
            routing.failover = true;
            quotas[0].used = 41.0;
            quotas[0].secondary_label = Some("Failover complete · duplicates hidden".to_owned());
            agents[0].current_step = Some("Routed by Magpie · Pool B".to_owned());
        }
        MockScenario::Sleep => {
            for (index, session) in agents.iter_mut().enumerate() {
                session.status = AgentStatus::Idle;
                session.plan_progress = None;
                session.pending_approval = None;
                session.current_step = Some(if index == 0 {
                    "All local agents are quiet".to_owned()
                } else {
                    "Sleeping · no background polling".to_owned()
                });
            }
        }
    }

    DockSnapshot {
        agents,
        quotas,
        network: Vec::new(),
        routing,
        active_scenario: scenario,
        outbound_enabled: false,
        mode: "mock".to_owned(),
        updated_at: timestamp,
    }
}

pub fn respond_to_approval(snapshot: &mut DockSnapshot, session_id: &str, approved: bool) -> bool {
    let Some(session) = snapshot
        .agents
        .iter_mut()
        .find(|session| session.id == session_id && session.pending_approval.is_some())
    else {
        return false;
    };

    session.pending_approval = None;
    session.updated_at = now();
    if approved {
        session.status = AgentStatus::RunningTool;
        session.current_step = Some("已允许 · 继续模拟检查".to_owned());
        if let Some(progress) = session.plan_progress.as_mut() {
            progress.current = (progress.current + 1).min(progress.total);
        }
    } else {
        session.status = AgentStatus::Idle;
        session.current_step = Some("已拒绝 · 模拟会话已停止".to_owned());
        session.plan_progress = None;
    }
    snapshot.updated_at = now();
    true
}

pub fn tick(snapshot: &mut DockSnapshot) -> bool {
    if snapshot.active_scenario == MockScenario::Sleep {
        return false;
    }

    let mut changed = false;
    for session in &mut snapshot.agents {
        if session.status != AgentStatus::RunningTool {
            continue;
        }
        let Some(progress) = session.plan_progress.as_mut() else {
            continue;
        };
        if progress.current < progress.total {
            progress.current += 1;
            session.updated_at = now();
            if progress.current == progress.total {
                session.status = AgentStatus::Completed;
                session.current_step = Some("模拟计划已完成".to_owned());
            }
            changed = true;
        }
    }
    if changed {
        snapshot.updated_at = now();
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn agent<'a>(snapshot: &'a DockSnapshot, id: &str) -> &'a AgentSession {
        snapshot.agents.iter().find(|session| session.id == id).unwrap()
    }

    #[test]
    fn every_scenario_is_offline_and_marked_mock() {
        for scenario in [
            MockScenario::Live,
            MockScenario::CodexApproval,
            MockScenario::AntigravityLow,
            MockScenario::MagpieFailover,
            MockScenario::Sleep,
        ] {
            let snapshot = snapshot(scenario);
            assert_eq!(snapshot.active_scenario, scenario);
            assert!(!snapshot.outbound_enabled);
            assert!(snapshot.network.is_empty());
            assert_eq!(snapshot.mode, "mock");
            for session in &snapshot.agents {
                let step = session.current_step.as_deref().unwrap_or_default();
                assert!(step.chars().count() <= 80, "summary too long: {step}");
            }
        }
    }

    #[test]
    fn codex_approval_scenario_requests_inline_approval() {
        let snapshot = snapshot(MockScenario::CodexApproval);
        let codex = agent(&snapshot, "codex-local");
        assert_eq!(codex.status, AgentStatus::NeedsApproval);
        assert!(codex.pending_approval.as_ref().unwrap().can_respond_inline);
    }

    #[test]
    fn antigravity_low_drops_below_alert_threshold() {
        let snapshot = snapshot(MockScenario::AntigravityLow);
        let pool = snapshot.quotas.iter().find(|q| q.id == "antigravity-5h").unwrap();
        let remaining = (pool.limit - pool.used) / pool.limit * 100.0;
        assert!(remaining <= 15.0);
    }

    #[test]
    fn magpie_failover_switches_pool() {
        let snapshot = snapshot(MockScenario::MagpieFailover);
        assert!(snapshot.routing.failover);
        assert_eq!(snapshot.routing.previous_pool.as_deref(), Some("Pool A · Kimi"));
        assert_ne!(snapshot.routing.active_pool, "Pool A · Kimi");
    }

    #[test]
    fn approving_advances_and_denying_stops() {
        let mut approved = snapshot(MockScenario::CodexApproval);
        assert!(respond_to_approval(&mut approved, "codex-local", true));
        let codex = agent(&approved, "codex-local");
        assert_eq!(codex.status, AgentStatus::RunningTool);
        assert!(codex.pending_approval.is_none());
        assert_eq!(codex.plan_progress.as_ref().unwrap().current, 4);

        let mut denied = snapshot(MockScenario::CodexApproval);
        assert!(respond_to_approval(&mut denied, "codex-local", false));
        let codex = agent(&denied, "codex-local");
        assert_eq!(codex.status, AgentStatus::Idle);
        assert!(codex.plan_progress.is_none());
    }

    #[test]
    fn approval_is_ignored_without_pending_request() {
        let mut snapshot = snapshot(MockScenario::Live);
        assert!(!respond_to_approval(&mut snapshot, "codex-local", true));
        assert!(!respond_to_approval(&mut snapshot, "does-not-exist", true));
        let mut once = super::snapshot(MockScenario::CodexApproval);
        assert!(respond_to_approval(&mut once, "codex-local", true));
        assert!(!respond_to_approval(&mut once, "codex-local", true), "second reply is a no-op");
    }

    #[test]
    fn tick_advances_running_plans_until_completed() {
        let mut snapshot = snapshot(MockScenario::Live);
        let mut ticks = 0;
        while tick(&mut snapshot) {
            ticks += 1;
            assert!(ticks < 20, "tick must terminate");
        }
        assert_eq!(ticks, 4, "Codex plan goes 3/7 → 7/7");
        let codex = agent(&snapshot, "codex-local");
        assert_eq!(codex.status, AgentStatus::Completed);
        let progress = codex.plan_progress.as_ref().unwrap();
        assert_eq!(progress.current, progress.total);
        // Thinking agents are not advanced by the clock.
        assert_eq!(agent(&snapshot, "antigravity-local").plan_progress.as_ref().unwrap().current, 1);
    }

    #[test]
    fn sleep_scenario_never_ticks() {
        let mut snapshot = snapshot(MockScenario::Sleep);
        assert!(!tick(&mut snapshot));
        assert!(snapshot.agents.iter().all(|session| session.status == AgentStatus::Idle));
    }
}
