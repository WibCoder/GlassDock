import { useEffect, useRef } from "react";
import { AnimatePresence } from "framer-motion";
import { CompactPill } from "./components/CompactPill";
import { Drawer } from "./components/Drawer";
import { useTheme } from "./hooks/useTheme";
import { commands, useHitRegionReporter, useNativeBridge } from "./lib/native";
import { useDockStore } from "./store/dockStore";

export default function App() {
  const capsuleRef = useRef<HTMLDivElement>(null);
  const drawerRef = useRef<HTMLElement>(null);
  const hoverTimer = useRef<number | null>(null);
  const closeTimer = useRef<number | null>(null);
  const expanded = useDockStore((state) => state.expanded);
  const pinned = useDockStore((state) => state.pinned);
  const privacyOpen = useDockStore((state) => state.privacyOpen);
  const dockPosition = useDockStore((state) => state.settings.dockPosition);
  const freeFlowUp = useDockStore((state) => state.settings.freeFlowUp);
  const freeAlignment = useDockStore((state) => state.settings.freeAlignment);
  const scenario = useDockStore((state) => state.snapshot.activeScenario);

  useNativeBridge();
  useTheme();
  useHitRegionReporter(capsuleRef, drawerRef);

  useEffect(() => {
    const interval = window.setInterval(() => useDockStore.getState().setNow(Date.now()), 1000);
    return () => window.clearInterval(interval);
  }, []);

  useEffect(() => {
    void commands.setPanelExpanded(expanded);
  }, [expanded]);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== "Escape") return;
      const store = useDockStore.getState();
      store.setPrivacyOpen(false);
      store.setExpanded(false);
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, []);

  useEffect(() => () => {
    if (hoverTimer.current) window.clearTimeout(hoverTimer.current);
    if (closeTimer.current) window.clearTimeout(closeTimer.current);
  }, []);

  const onHover = (hovered: boolean) => {
    if (hoverTimer.current) window.clearTimeout(hoverTimer.current);
    if (closeTimer.current) window.clearTimeout(closeTimer.current);
    const store = useDockStore.getState();
    if (hovered) {
      if (!store.expanded) {
        hoverTimer.current = window.setTimeout(() => store.setExpanded(true), 420);
      }
      return;
    }
    if (store.expanded && !store.pinned && !store.privacyOpen) {
      closeTimer.current = window.setTimeout(() => store.setExpanded(false), 280);
    }
  };

  const flowUp = dockPosition === "bottom-right" || (dockPosition === "free-float" && freeFlowUp);
  const alignRight = ["top-right", "bottom-right"].includes(dockPosition) || (dockPosition === "free-float" && freeAlignment === "right");

  return (
    <main
      className={`dock-stage ${flowUp ? "flow-up" : "flow-down"} ${alignRight ? "align-right" : "align-center"}`}
      aria-label="GlassDock AI 编程状态与额度悬浮坞"
      data-position={dockPosition}
    >
      <CompactPill capsuleRef={capsuleRef} onHover={onHover} />
      <AnimatePresence>
        {expanded && <Drawer key="drawer" drawerRef={drawerRef} onHover={onHover} />}
      </AnimatePresence>
      <div className="visually-hidden" aria-live="polite">
        当前 Mock 场景：{scenario}
      </div>
      {!pinned && !privacyOpen && <span className="visually-hidden">按 Escape 收起面板</span>}
    </main>
  );
}
