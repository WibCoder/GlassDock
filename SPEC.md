# GlassDock — Open-Source, Local-First AI Agent & Quota Dock for Windows

## 1. Vision & Core Principles

GlassDock is a lightweight, MIT-licensed Windows desktop floating dock (Dynamic Island alternative) that tracks **real-time AI coding agent status** and **multi-platform quota/burn-rate** with equal priority (50/50 balance).

### Non-Negotiable Privacy Rules ("Glass-Box Architecture")

1. **Local-First & Zero Telemetry**: 0 analytics, 0 crash uploads, 0 silent outbound connections.
2. **Offline Passive Mode by Default**: All adapters default to reading local files, local CLI outputs, local Language Servers, or `127.0.0.1` hooks. Outbound HTTP requests are **disabled by default** unless the user explicitly enables a whitelisted provider endpoint.
3. **Zero Prompt/Code Persistence**: Never write user prompts, source code, or raw terminal outputs to disk or logs. Keep only sanitized short summaries (e.g., `Running: npm test`, max 80 chars) in memory.
4. **Built-in Network Auditor**: Every outbound HTTP request made by the app (if any user-enabled poller is active) MUST pass through a centralized Rust `AuditedHttpClient` that logs `{ timestamp, domain, path, status, bytes }` and exposes it live in the **Privacy Inspector** UI.
5. **Credential Safety**: Any optional API key stored by the user MUST use Windows DPAPI (`windows-rs` / `keyring` crate backed by Windows Credential Manager), never plaintext JSON/env files.

---

## 2. Tech Stack

- **Shell & Backend**: Tauri v2 (Rust) + `windows-rs` (Win32 API for Acrylic/Mica, click-through hit-testing, edge snapping, fullscreen detection, HWND window focus jump, system tray).
- **Frontend**: React 19 + TypeScript + Vite + Tailwind CSS v4 + Framer Motion (60/120fps spring physics) + Lucide Icons.
- **State Management**: Zustand (frontend) synced via Tauri Events from Rust `AppState`.
- **License**: MIT.

---

## 3. Visual Design System (Dual Built-in Themes)

Users can switch themes in 1 click or follow Windows system light/dark mode.

### Theme A: Obsidian Glass (极客冷峻暗黑磨砂)

- Surface: Deep translucent charcoal (`rgba(15, 20, 26, 0.78)`) + backdrop blur (`20px`) + subtle `1px` specular inner border (`rgba(255, 255, 255, 0.10)`).
- Accents: Crisp brand status glows (Codex emerald `#10B981`, Antigravity cobalt `#3B82F6`, Kimi cyan `#06B6D4`, Magpie amber `#F59E0B`, Approval alert coral `#F97316`).
- Typography: Inter / Segoe UI Variable for labels + JetBrains Mono with `font-variant-numeric: tabular-nums` for all token/quota/timer numbers (prevent horizontal jitter).

### Theme B: Cloud Frost (柔和通透浅色磨砂 / Fluent)

- Surface: Airy frosted white (`rgba(248, 250, 252, 0.76)`) + backdrop blur (`22px`) + crisp `1px` light edge (`rgba(15, 23, 42, 0.08)`) + soft elevation shadow.
- Accents: Refined, high-contrast muted tints that remain legible over bright wallpapers and white browser tabs.

---

## 4. Windowing & Multi-Position Docking (Windows Native UX)

The floating pill MUST solve Windows usability pain points:

1. **Supported Snap Presets (1-click switchable + free drag with magnetic snap)**:
   - `top-center`: Centered at top edge (classic island).
   - `top-right`: Top edge offset right (avoids browser tabs & IDE menus).
   - `bottom-right`: Floating neatly above the Windows taskbar notification area.
   - `free-float`: User-dragged custom coordinate remembered per monitor DPI/resolution.
2. **Smart Anti-Intrusion**:
   - Hidden from `Alt+Tab` switcher and Taskbar (`WS_EX_TOOLWINDOW`).
   - Transparent bounding box MUST be **click-through** (`WS_EX_TRANSPARENT` toggled dynamically based on cursor hit-testing over the actual pill/drawer DOM bounds).
   - **Fullscreen Auto-Dodge**: Detect foreground fullscreen apps/games; configurable behavior (`auto-hide` | `mini-dot` | `stay-visible`).
   - **Non-Focus-Stealing Hover**: Expanding preview on hover must NOT steal keyboard focus from the active IDE/terminal.

---

## 5. Balanced 50/50 UI Layout (Agent Live State + Quota Radar)

### A. Compact Pill (Default Floating Bar, ~280px–340px wide, 38px tall)

Split visually into two balanced halves with a subtle vertical divider:

- **Left Half (Agent Pulse)**:
  - Animated status dot/ring + active agent count & current top-priority agent badge (e.g., `Codex · Running tests` or `Kimi · Needs Approval`).
  - Thin `2px` glowing progress bar along the bottom edge when a multi-step plan is running.
- **Right Half (Quota Pulse)**:
  - Most urgent quota pool (lowest % remaining or active Magpie pool), e.g., `AGY 5h: 64%` + mini circular ring + burn-rate arrow/dot.
- **Idle Collapse Option**: Optional ultra-slim mode (4px glowing edge bar or tiny 120px micro-pill) when all agents are idle.
- **Alert Morphing**: When an agent hits `needs_approval` or quota drops below threshold (default 15%), the pill smoothly springs open slightly with an amber/coral breathing border showing inline `Allow` / `Deny` / `Jump to Window` micro-buttons.

### B. Expanded Control Drawer (Click or Hover-Hold to Expand, ~420px wide)

Clean two-section dashboard (50/50 visual weight) + quick footer:

1. **Section 1: Live Agents (Top Half)**
   - Cards for active sessions across `Codex`, `Antigravity`, `Kimi Code`, `Custom/Webhook`.
   - Each card shows: Provider icon, sanitized task step, elapsed timer, step progress (`3/7`), status pill, inline approval buttons (when supported), and a **Focus Window** button (Win32 `SetForegroundWindow` jump).
2. **Section 2: Quota & Burn-Rate Radar (Bottom Half)**
   - Unified quota bars with **reset countdown** & **30-min burn-rate Sparkline** ("~45m runway at current pace").
   - **Magpie Pool View**: Shows pooled accounts/routing groups and active failover status, automatically deduplicating providers managed by Magpie.
   - **Antigravity Dual-Track Bar**: Displays both `5h Sprint` and `7d Weekly Baseline` cleanly side-by-side.
3. **Drawer Footer**:
   - Quick toggles: Theme switch (Obsidian / Cloud), Dock Position cycle, Mute Alerts, and a green shield badge (`0 outbound calls`) that opens the **Privacy Inspector & Settings**.

---

## 6. First-Batch Adapters Architecture (Plugin Trait in Rust)

All adapters implement a common Rust trait `AgentQuotaAdapter` and output standardized DTOs:

1. **`magpie` Adapter**: Polls local `magpie quota --json` (or local Magpie gateway endpoint) & local sessions. Acts as primary aggregator to avoid duplicate API polling.
2. **`antigravity` Adapter**: Reads local Antigravity IDE / `agy` CLI local Language Server for active tasks + 5h/7d quota pools.
3. **`codex` Adapter**: Watches local Codex session logs (`notify` crate) + accepts local `127.0.0.1:<port>/hook` events with per-boot random Bearer token.
4. **`kimi_code` Adapter**: Watches local Kimi Code CLI session/state + links quota via Magpie (preferred) or optional user-whitelisted balance check.
5. **`generic_webhook` Adapter**: Lets any script or future AI tool push status updates to `http://127.0.0.1:<port>/v1/event`.

### Core Shared Data Contract (`src/types/schema.ts`)

```ts
export type ProviderId = 'codex' | 'antigravity' | 'kimi-code' | 'magpie' | 'custom';
export type AgentStatus = 'idle' | 'thinking' | 'running_tool' | 'needs_approval' | 'completed' | 'error';
export type DockPosition = 'top-center' | 'top-right' | 'bottom-right' | 'free-float';
export type ThemeMode = 'obsidian' | 'cloud' | 'system';

export interface AgentSession {
  id: string;
  provider: ProviderId;
  displayName: string;
  status: AgentStatus;
  currentStep?: string; // Sanitized short summary, never persisted
  planProgress?: { current: number; total: number };
  pendingApproval?: {
    approvalId: string;
    actionSummary: string;
    canRespondInline: boolean;
  };
  windowHandle?: number; // Win32 HWND for 1-click focus jump
  startedAt: number;
  updatedAt: number;
}

export interface QuotaPool {
  id: string;
  provider: ProviderId;
  label: string;              // e.g. "Antigravity 5h Sprint", "Magpie · Daily Coding"
  secondaryLabel?: string;    // e.g. "7d Baseline: 78%" or "Failover: Kimi -> Codex"
  used: number;
  limit: number;
  unit: 'percent' | 'tokens' | 'credits' | 'usd';
  resetAt?: number;           // Unix ms
  burnHistory: number[];      // Last 12 buckets (5-min intervals) for Sparkline
  estimatedMinutesLeft?: number;
  source: 'magpie_local' | 'local_server' | 'local_log' | 'official_api';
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
```

---

## 7. Phased Milestones

### M1 — Native Glass Shell & Offline Mock Simulator

Deliver a complete, locally runnable Windows floating dock with a transparent, frameless, always-on-top tool window; Obsidian Glass and Cloud Frost themes; top-center, top-right, bottom-right, and free-float docking with magnetic snapping; dynamic DOM-bounds-driven mouse click-through; a balanced 50/50 Agent/Quota interface; and a pure-offline Mock scenario simulator. Mock scenarios cover Codex approvals, Antigravity low-quota alerts, Magpie pool failover and deduplication, and silent idle/sleep behavior. No real provider credentials, outbound requests, prompts, source code, or raw terminal output are used or persisted.

### M2 — Audited Local Integrations & Window Actions

Implement the centralized Rust `AuditedHttpClient` with explicit opt-in endpoint allowlisting and live Privacy Inspector entries; add the authenticated `127.0.0.1` hook with a per-boot random bearer token; implement safe Win32 HWND focus jumps; and connect the real local Magpie and Codex adapters while preserving offline defaults and sanitized, memory-only session summaries.

### M3 — Expanded Adapters, Burn-Rate & Inline Approval

Connect the read-only local Antigravity Language Server and Kimi Code CLI state adapters, including Magpie-linked quota deduplication. Add live 30-minute burn-rate Sparklines and runway estimates, plus end-to-end inline approval through authenticated local provider integrations.

### M4 — Reproducible Release Engineering

Add GitHub Actions workflows for reproducible Windows builds and packaging, publish MIT-licensed source and versioned release artifacts, and document the build provenance and release verification process without introducing telemetry or plaintext credentials.
