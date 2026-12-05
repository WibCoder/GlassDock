import { Clock3, ListChecks } from "lucide-react";
import { formatElapsed, statusLabels } from "../lib/format";
import { useDockStore } from "../store/dockStore";
import { ApprovalControls } from "./ApprovalControls";
import { ProviderBadge } from "./ProviderBadge";

export function AgentSection() {
  const agents = useDockStore((state) => state.snapshot.agents);
  const now = useDockStore((state) => state.now);

  return (
    <section className="dashboard-section" aria-labelledby="agents-heading">
      <div className="section-heading">
        <h2 id="agents-heading">实时智能体</h2>
        <span className="section-count tabular">{agents.length} 个本地会话</span>
      </div>
      <div className="section-scroll">
        {agents.length === 0 && <p className="empty-state">正在等待 Rust 本地状态…</p>}
        {agents.map((agent) => (
          <article className="agent-card" key={agent.id} data-status={agent.status}>
            <div className="agent-card-top">
              <ProviderBadge provider={agent.provider} />
              <div className="agent-identity">
                <strong>{agent.displayName}</strong>
                <span className="agent-step">{agent.currentStep ?? "无当前任务"}</span>
              </div>
              <span className="status-chip" data-status={agent.status}>
                {statusLabels[agent.status]}
              </span>
            </div>
            <div className="agent-meta">
              <span className="tabular"><Clock3 size={11} aria-hidden="true" />{formatElapsed(agent.startedAt, now)}</span>
              {agent.planProgress && (
                <span className="tabular"><ListChecks size={11} aria-hidden="true" />{agent.planProgress.current}/{agent.planProgress.total}</span>
              )}
              <span className="mock-label">模拟</span>
              {agent.pendingApproval?.canRespondInline && <ApprovalControls sessionId={agent.id} />}
            </div>
            {agent.planProgress && (
              <div className="thin-progress" aria-hidden="true">
                <span style={{ inlineSize: `${(agent.planProgress.current / agent.planProgress.total) * 100}%` }} />
              </div>
            )}
          </article>
        ))}
      </div>
    </section>
  );
}
