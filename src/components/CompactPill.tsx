import type { RefObject } from "react";
import { motion } from "framer-motion";
import { ChevronUp, GripVertical, Moon, ShieldAlert } from "lucide-react";
import { priorityAgent, remainingPercent, urgentQuota } from "../lib/format";
import { commands } from "../lib/native";
import { useDockStore } from "../store/dockStore";
import { ApprovalControls } from "./ApprovalControls";
import { ProviderBadge } from "./ProviderBadge";

interface CompactPillProps {
  capsuleRef: RefObject<HTMLDivElement | null>;
  onHover: (hovered: boolean) => void;
}

export function CompactPill({ capsuleRef, onHover }: CompactPillProps) {
  const snapshot = useDockStore((state) => state.snapshot);
  const expanded = useDockStore((state) => state.expanded);
  const pinned = useDockStore((state) => state.pinned);
  const setExpanded = useDockStore((state) => state.setExpanded);
  const muted = useDockStore((state) => state.settings.muteAlerts);
  const fullscreenActive = useDockStore((state) => state.fullscreenActive);
  const fullscreenBehavior = useDockStore((state) => state.settings.fullscreenBehavior);
  const agent = priorityAgent(snapshot.agents);
  const quota = urgentQuota(snapshot.quotas);
  const approval = agent?.pendingApproval;
  const quotaLow = quota ? remainingPercent(quota) <= 15 : false;
  const alert = Boolean(approval || quotaLow);
  const sleeping = snapshot.activeScenario === "sleep";
  const miniDot = fullscreenActive && fullscreenBehavior === "mini-dot";
  const activeCount = snapshot.agents.filter((session) => ["thinking", "running_tool", "needs_approval"].includes(session.status)).length;

  if (miniDot) {
    return (
      <motion.div ref={capsuleRef} className="mini-dot glass-surface" initial={{ opacity: 0 }} animate={{ opacity: 1 }}>
        <button type="button" aria-label="展开 GlassDock" onClick={() => setExpanded(true, true)} />
      </motion.div>
    );
  }

  return (
    <motion.div
      ref={capsuleRef}
      layout
      transition={{ type: "spring", stiffness: 460, damping: 34 }}
      className={`compact-pill glass-surface ${alert ? "is-alert" : ""} ${approval ? "has-approval" : ""} ${sleeping ? "is-sleeping" : ""}`}
      data-alert={alert}
      data-muted={muted}
      onMouseEnter={() => onHover(true)}
      onMouseLeave={() => onHover(false)}
    >
      {!sleeping && (
        <button
          type="button"
          className="drag-handle"
          aria-label="拖拽 GlassDock，释放后边缘磁吸"
          onPointerDown={(event) => {
            if (event.button !== 0) return;
            event.preventDefault();
            void commands.beginDrag();
          }}
        >
          <GripVertical size={13} aria-hidden="true" />
        </button>
      )}

      <button
        type="button"
        className="capsule-content"
        aria-expanded={expanded}
        aria-label={expanded ? "收起 GlassDock 控制面板" : "展开 GlassDock 控制面板"}
        onClick={() => setExpanded(!expanded, !expanded ? true : !pinned)}
      >
        {sleeping ? (
          <span className="sleep-content">
            <Moon size={13} aria-hidden="true" />
            <span>静默休眠</span>
            <span className="sleep-dot" aria-hidden="true" />
          </span>
        ) : (
          <>
            <span className="capsule-half agent-pulse">
              <span className="status-orbit" data-status={agent?.status ?? "idle"} aria-hidden="true" />
              <ProviderBadge provider={agent?.provider ?? "custom"} small />
              <span className="capsule-copy">
                <span className="capsule-title">{agent?.displayName ?? "GlassDock"}</span>
                <span className="capsule-subtitle">{agent?.status === "needs_approval" ? "需要审批" : `${activeCount} 个活跃`}</span>
              </span>
            </span>
            <span className="capsule-divider" aria-hidden="true" />
            <span className="capsule-half quota-pulse">
              <span className="capsule-copy">
                <span className="capsule-title">{quota?.provider === "antigravity" ? "AGY" : "Magpie"}</span>
                <span className="capsule-subtitle">{quota?.id.includes("5h") ? "5h Sprint" : "额度池"}</span>
              </span>
              <span className={`quota-number ${quotaLow ? "quota-low" : ""}`}>
                {quota ? `${Math.round(remainingPercent(quota))}%` : "--"}
              </span>
              {quotaLow && <ShieldAlert size={13} aria-label="低额度预警" />}
              <ChevronUp className={`expand-chevron ${expanded ? "is-expanded" : ""}`} size={13} aria-hidden="true" />
            </span>
          </>
        )}
      </button>

      {approval && agent && (
        <div className="capsule-approval-row">
          <span>Codex 模拟审批</span>
          <ApprovalControls sessionId={agent.id} compact />
        </div>
      )}

      {agent?.planProgress && !sleeping && (
        <span
          className="capsule-progress"
          role="progressbar"
          aria-label={`${agent.displayName} 步骤进度`}
          aria-valuemin={0}
          aria-valuemax={agent.planProgress.total}
          aria-valuenow={agent.planProgress.current}
          style={{ inlineSize: `${(agent.planProgress.current / agent.planProgress.total) * 100}%` }}
        />
      )}
    </motion.div>
  );
}
