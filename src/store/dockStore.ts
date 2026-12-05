import { create } from "zustand";
import type { DockSnapshot, ThemeMode, WindowSettings } from "../types/schema";

const initialSnapshot: DockSnapshot = {
  agents: [],
  quotas: [],
  network: [],
  routing: {
    activePool: "等待本地核心",
    failover: false,
    deduplicatedProviders: 0,
  },
  activeScenario: "live",
  outboundEnabled: false,
  mode: "mock",
  updatedAt: 0,
};

const initialSettings: WindowSettings = {
  themeMode: "obsidian",
  dockPosition: "top-center",
  fullscreenBehavior: "auto-hide",
  muteAlerts: false,
  freeFlowUp: false,
  freeAlignment: "center",
};

interface DockState {
  snapshot: DockSnapshot;
  settings: WindowSettings;
  hydrated: boolean;
  native: boolean;
  expanded: boolean;
  pinned: boolean;
  privacyOpen: boolean;
  fullscreenActive: boolean;
  now: number;
  commandError: string | null;
  applySnapshot: (snapshot: DockSnapshot) => void;
  applySettings: (settings: WindowSettings) => void;
  setConnection: (native: boolean, hydrated: boolean) => void;
  setExpanded: (expanded: boolean, pinned?: boolean) => void;
  setPrivacyOpen: (open: boolean) => void;
  setFullscreenActive: (active: boolean) => void;
  setThemeMode: (themeMode: ThemeMode) => void;
  setNow: (now: number) => void;
  setCommandError: (message: string | null) => void;
}

export const useDockStore = create<DockState>((set) => ({
  snapshot: initialSnapshot,
  settings: initialSettings,
  hydrated: false,
  native: false,
  expanded: false,
  pinned: false,
  privacyOpen: false,
  fullscreenActive: false,
  now: Date.now(),
  commandError: null,
  applySnapshot: (snapshot) => set({ snapshot, commandError: null }),
  applySettings: (settings) => set({ settings }),
  setConnection: (native, hydrated) => set({ native, hydrated }),
  setExpanded: (expanded, pinned) =>
    set((state) => ({
      expanded,
      pinned: pinned ?? (expanded ? state.pinned : false),
      privacyOpen: expanded ? state.privacyOpen : false,
    })),
  setPrivacyOpen: (open) =>
    set({ privacyOpen: open, expanded: open || useDockStore.getState().expanded, pinned: open || useDockStore.getState().pinned }),
  setFullscreenActive: (fullscreenActive) => set({ fullscreenActive }),
  setThemeMode: (themeMode) =>
    set((state) => ({ settings: { ...state.settings, themeMode } })),
  setNow: (now) => set({ now }),
  setCommandError: (commandError) => set({ commandError }),
}));
