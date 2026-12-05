export type ProviderId = "codex" | "antigravity" | "kimi-code" | "magpie" | "custom";
export type AgentStatus = "idle" | "thinking" | "running_tool" | "needs_approval" | "completed" | "error";
export type DockPosition = "top-center" | "top-right" | "bottom-right" | "free-float";
export type ThemeMode = "obsidian" | "cloud" | "system";
export type MockScenario = "live" | "codex-approval" | "antigravity-low" | "magpie-failover" | "sleep";
export type FullscreenBehavior = "auto-hide" | "mini-dot" | "stay-visible";
export type HorizontalAlignment = "center" | "right";

export interface AgentSession {
  id: string;
  provider: ProviderId;
  displayName: string;
  status: AgentStatus;
  currentStep?: string;
  planProgress?: { current: number; total: number };
  pendingApproval?: {
    approvalId: string;
    actionSummary: string;
    canRespondInline: boolean;
  };
  windowHandle?: number;
  startedAt: number;
  updatedAt: number;
}

export interface QuotaPool {
  id: string;
  provider: ProviderId;
  label: string;
  secondaryLabel?: string;
  used: number;
  limit: number;
  unit: "percent" | "tokens" | "credits" | "usd";
  resetAt?: number;
  burnHistory: number[];
  estimatedMinutesLeft?: number;
  source: "magpie_local" | "local_server" | "local_log" | "official_api";
}

export interface NetworkAuditEntry {
  id: string;
  timestamp: number;
  adapter: string;
  method: string;
  domain: string;
  statusCode: number;
  bytes: number;
}

export interface MagpieRouting {
  activePool: string;
  previousPool?: string;
  failover: boolean;
  deduplicatedProviders: number;
}

export interface DockSnapshot {
  agents: AgentSession[];
  quotas: QuotaPool[];
  network: NetworkAuditEntry[];
  routing: MagpieRouting;
  activeScenario: MockScenario;
  outboundEnabled: boolean;
  mode: "mock";
  updatedAt: number;
}

export interface WindowSettings {
  themeMode: ThemeMode;
  dockPosition: DockPosition;
  fullscreenBehavior: FullscreenBehavior;
  muteAlerts: boolean;
  freeFlowUp: boolean;
  freeAlignment: HorizontalAlignment;
}

export interface HitRegion {
  id: "capsule" | "drawer";
  left: number;
  top: number;
  width: number;
  height: number;
}
