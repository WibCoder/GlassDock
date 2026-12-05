import type { AgentSession, AgentStatus, ProviderId, QuotaPool } from "../types/schema";

export function remainingPercent(pool: QuotaPool) {
  if (pool.limit <= 0) return 0;
  return Math.max(0, Math.min(100, 100 - (pool.used / pool.limit) * 100));
}

export function formatCountdown(resetAt: number | undefined, now: number) {
  if (!resetAt) return "无重置时间";
  const seconds = Math.max(0, Math.floor((resetAt - now) / 1000));
  const days = Math.floor(seconds / 86400);
  const hours = Math.floor((seconds % 86400) / 3600);
  const minutes = Math.floor((seconds % 3600) / 60);
  const secs = seconds % 60;
  if (days > 0) return `${days}d ${hours}h`;
  if (hours > 0) return `${hours}h ${String(minutes).padStart(2, "0")}m`;
  return `${minutes}m ${String(secs).padStart(2, "0")}s`;
}

export function formatElapsed(startedAt: number, now: number) {
  const total = Math.max(0, Math.floor((now - startedAt) / 1000));
  const minutes = Math.floor(total / 60);
  const seconds = total % 60;
  return `${String(minutes).padStart(2, "0")}:${String(seconds).padStart(2, "0")}`;
}

export const statusLabels: Record<AgentStatus, string> = {
  idle: "空闲",
  thinking: "思考中",
  running_tool: "执行中",
  needs_approval: "待审批",
  completed: "已完成",
  error: "错误",
};

export const providerLabels: Record<ProviderId, string> = {
  codex: "CX",
  antigravity: "AG",
  "kimi-code": "KC",
  magpie: "MP",
  custom: "WH",
};

export function priorityAgent(agents: AgentSession[]) {
  const priority: Record<AgentStatus, number> = {
    needs_approval: 0,
    error: 1,
    running_tool: 2,
    thinking: 3,
    completed: 4,
    idle: 5,
  };
  return [...agents].sort((a, b) => priority[a.status] - priority[b.status])[0];
}

export function urgentQuota(quotas: QuotaPool[]) {
  return [...quotas].sort((a, b) => remainingPercent(a) - remainingPercent(b))[0];
}
