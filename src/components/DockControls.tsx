import { Monitor, Moon, Move, ShieldCheck, Sun, Volume2, VolumeX } from "lucide-react";
import { commands } from "../lib/native";
import { useDockStore } from "../store/dockStore";
import type { DockPosition } from "../types/schema";

const dockOrder: DockPosition[] = ["top-center", "top-right", "bottom-right", "free-float"];
const dockLabels: Record<DockPosition, string> = {
  "top-center": "顶部居中",
  "top-right": "顶部靠右",
  "bottom-right": "右下任务栏",
  "free-float": "自由磁吸",
};

export function DockControls() {
  const settings = useDockStore((state) => state.settings);
  const privacyOpen = useDockStore((state) => state.privacyOpen);
  const setPrivacyOpen = useDockStore((state) => state.setPrivacyOpen);
  const outbound = useDockStore((state) => state.snapshot.network.length);
  const nextDock = dockOrder[(dockOrder.indexOf(settings.dockPosition) + 1) % dockOrder.length];

  return (
    <footer className="dock-controls" aria-label="GlassDock 快捷设置">
      <button
        type="button"
        className="icon-button"
        aria-label={document.documentElement.dataset.theme === "cloud" ? "切换 Obsidian Glass 深色主题" : "切换 Cloud Frost 浅色主题"}
        onClick={() => {
          const current = document.documentElement.dataset.theme === "cloud" ? "cloud" : "obsidian";
          void commands.setThemeMode(current === "cloud" ? "obsidian" : "cloud");
        }}
      >
        {document.documentElement.dataset.theme === "cloud" ? <Moon size={14} aria-hidden="true" /> : <Sun size={14} aria-hidden="true" />}
      </button>
      <button
        type="button"
        className="icon-button"
        aria-label="跟随 Windows 系统主题"
        aria-pressed={settings.themeMode === "system"}
        onClick={() => void commands.setThemeMode("system")}
      >
        <Monitor size={13} aria-hidden="true" />
      </button>
      <button type="button" className="dock-position-button" onClick={() => void commands.setDockPosition(nextDock)} aria-label={`当前${dockLabels[settings.dockPosition]}，点击切换停靠位置`}>
        <Move size={12} aria-hidden="true" />
        <span>{dockLabels[settings.dockPosition]}</span>
      </button>
      <button
        type="button"
        className="icon-button"
        aria-label={settings.muteAlerts ? "开启告警动效" : "静默告警动效"}
        aria-pressed={settings.muteAlerts}
        onClick={() => void commands.setMuted(!settings.muteAlerts)}
      >
        {settings.muteAlerts ? <VolumeX size={14} aria-hidden="true" /> : <Volume2 size={14} aria-hidden="true" />}
      </button>
      <span className="controls-spacer" />
      <button type="button" className="privacy-button" aria-expanded={privacyOpen} onClick={() => setPrivacyOpen(!privacyOpen)}>
        <ShieldCheck size={14} aria-hidden="true" />
        <span className="tabular">{outbound} outbound</span>
      </button>
    </footer>
  );
}
