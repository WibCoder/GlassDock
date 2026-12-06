import { useEffect, type RefObject } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { useDockStore } from "../store/dockStore";
import type {
  DockPosition,
  DockSnapshot,
  FullscreenBehavior,
  HitRegion,
  MockScenario,
  ThemeMode,
  WindowSettings,
} from "../types/schema";

export function isNativeAvailable() {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

/** How long to measure every frame after a layout change (covers spring animations). */
const BURST_MS = 900;
/** Safety net for changes that trigger no observer or animation event. */
const FALLBACK_MS = 500;

async function run(command: string, args?: Record<string, unknown>) {
  const store = useDockStore.getState();
  try {
    await invoke(command, args);
  } catch {
    store.setCommandError("本地命令未能完成，请重试");
  }
}

async function updateSettings(
  patch: Partial<WindowSettings>,
  command: string,
  args: Record<string, unknown>,
) {
  const store = useDockStore.getState();
  const previous = store.settings;
  store.applySettings({ ...previous, ...patch });
  try {
    await invoke(command, args);
  } catch {
    useDockStore.getState().applySettings(previous);
    useDockStore.getState().setCommandError("设置未能保存，请重试");
  }
}

export const commands = {
  applyScenario: (scenario: MockScenario) => run("apply_mock_scenario", { scenario }),
  respondToApproval: (sessionId: string, approved: boolean) =>
    run("respond_to_mock_approval", { sessionId, approved }),
  setDockPosition: (dockPosition: DockPosition) =>
    updateSettings({ dockPosition }, "set_dock_position", { position: dockPosition }),
  setThemeMode: (themeMode: ThemeMode) =>
    updateSettings({ themeMode }, "set_theme_mode", { themeMode }),
  setFullscreenBehavior: (fullscreenBehavior: FullscreenBehavior) =>
    updateSettings(
      { fullscreenBehavior },
      "set_fullscreen_behavior",
      { behavior: fullscreenBehavior },
    ),
  setMuted: (muteAlerts: boolean) =>
    updateSettings({ muteAlerts }, "set_muted", { muted: muteAlerts }),
  beginDrag: () => run("begin_drag"),
  setPanelExpanded: (expanded: boolean) => run("set_panel_expanded", { expanded }),
};

export function useNativeBridge() {
  useEffect(() => {
    if (!isNativeAvailable()) {
      useDockStore.getState().setConnection(false, true);
      return;
    }

    let disposed = false;
    const unlisteners: UnlistenFn[] = [];
    const store = useDockStore.getState();

    const register = async (event: string, handler: (payload: never) => void) => {
      const unlisten = await listen(event, (message) => handler(message.payload as never));
      if (disposed) unlisten();
      else unlisteners.push(unlisten);
    };

    void register("glassdock://snapshot", (payload: DockSnapshot) =>
      useDockStore.getState().applySnapshot(payload),
    );
    void register("glassdock://settings", (payload: WindowSettings) =>
      useDockStore.getState().applySettings(payload),
    );
    void register("glassdock://fullscreen", (payload: boolean) =>
      useDockStore.getState().setFullscreenActive(payload),
    );
    void register("glassdock://ui", (payload: "expand" | "collapse") => {
      useDockStore.getState().setExpanded(payload === "expand", payload === "expand");
    });

    void Promise.all([
      invoke<DockSnapshot>("get_snapshot"),
      invoke<WindowSettings>("get_settings"),
    ])
      .then(([snapshot, settings]) => {
        if (disposed) return;
        const current = useDockStore.getState();
        current.applySnapshot(snapshot);
        current.applySettings(settings);
        current.setConnection(true, true);
      })
      .catch(() => {
        if (!disposed) store.setCommandError("无法读取本地状态，请重启 GlassDock");
      });

    return () => {
      disposed = true;
      unlisteners.forEach((unlisten) => unlisten());
    };
  }, []);
}

export function useHitRegionReporter(
  capsuleRef: RefObject<HTMLElement | null>,
  drawerRef: RefObject<HTMLElement | null>,
) {
  const expanded = useDockStore((state) => state.expanded);
  const scenario = useDockStore((state) => state.snapshot.activeScenario);
  const fullscreenActive = useDockStore((state) => state.fullscreenActive);
  const flowUp = useDockStore((state) => state.settings.freeFlowUp);
  const dockPosition = useDockStore((state) => state.settings.dockPosition);

  useEffect(() => {
    if (!isNativeAvailable()) return;
    let previous = "";
    let disposed = false;

    const measure = () => {
      const regions: HitRegion[] = [];
      const capsule = capsuleRef.current?.getBoundingClientRect();
      const drawer = drawerRef.current?.getBoundingClientRect();
      if (capsule && capsule.width > 0 && capsule.height > 0) {
        regions.push({
          id: "capsule",
          left: capsule.left,
          top: capsule.top,
          width: capsule.width,
          height: capsule.height,
        });
      }
      if (expanded && drawer && drawer.width > 0 && drawer.height > 0) {
        regions.push({
          id: "drawer",
          left: drawer.left,
          top: drawer.top,
          width: drawer.width,
          height: drawer.height,
        });
      }
      const serialized = JSON.stringify(regions);
      if (serialized === previous || disposed) return;
      previous = serialized;
      void invoke("update_hit_regions", { regions }).catch(() => undefined);
    };

    const observer = new ResizeObserver(() => burst());
    if (capsuleRef.current) observer.observe(capsuleRef.current);
    if (drawerRef.current) observer.observe(drawerRef.current);

    // Layout/spring animations move elements without resizing them, so
    // measure every frame for a short burst after anything changes instead
    // of polling forever. A slow fallback catches anything missed.
    let frame = 0;
    let burstUntil = 0;
    const step = () => {
      frame = 0;
      measure();
      if (!disposed && performance.now() < burstUntil) frame = window.requestAnimationFrame(step);
    };
    function burst(duration = BURST_MS) {
      burstUntil = Math.max(burstUntil, performance.now() + duration);
      if (!frame && !disposed) frame = window.requestAnimationFrame(step);
    }
    const onAnimationEvent = () => burst();
    document.addEventListener("transitionrun", onAnimationEvent, true);
    document.addEventListener("transitionend", onAnimationEvent, true);
    document.addEventListener("animationstart", onAnimationEvent, true);
    window.addEventListener("resize", onAnimationEvent);
    measure();
    burst();
    const fallback = window.setInterval(measure, FALLBACK_MS);

    return () => {
      disposed = true;
      observer.disconnect();
      if (frame) window.cancelAnimationFrame(frame);
      window.clearInterval(fallback);
      document.removeEventListener("transitionrun", onAnimationEvent, true);
      document.removeEventListener("transitionend", onAnimationEvent, true);
      document.removeEventListener("animationstart", onAnimationEvent, true);
      window.removeEventListener("resize", onAnimationEvent);
    };
  }, [capsuleRef, drawerRef, expanded, scenario, fullscreenActive, flowUp, dockPosition]);
}
