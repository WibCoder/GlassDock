import type { RefObject } from "react";
import { motion } from "framer-motion";
import { ChevronDown, Glasses, ShieldCheck } from "lucide-react";
import { useDockStore } from "../store/dockStore";
import { AgentSection } from "./AgentSection";
import { DockControls } from "./DockControls";
import { MockScenarioPanel } from "./MockScenarioPanel";
import { PrivacyInspector } from "./PrivacyInspector";
import { QuotaSection } from "./QuotaSection";

interface DrawerProps {
  drawerRef: RefObject<HTMLElement | null>;
  onHover: (hovered: boolean) => void;
}

export function Drawer({ drawerRef, onHover }: DrawerProps) {
  const setExpanded = useDockStore((state) => state.setExpanded);
  const privacyOpen = useDockStore((state) => state.privacyOpen);
  const error = useDockStore((state) => state.commandError);
  const clearError = useDockStore((state) => state.setCommandError);

  return (
    <motion.aside
      ref={drawerRef}
      className="drawer glass-surface"
      aria-label="GlassDock 控制面板"
      initial={{ opacity: 0, scale: 0.97 }}
      animate={{ opacity: 1, scale: 1 }}
      exit={{ opacity: 0, scale: 0.98 }}
      transition={{ type: "spring", stiffness: 420, damping: 34 }}
      onMouseEnter={() => onHover(true)}
      onMouseLeave={() => onHover(false)}
    >
      <header className="drawer-header">
        <span className="brand-mark"><Glasses size={16} aria-hidden="true" /></span>
        <div className="brand-copy"><h1>GlassDock</h1><span>LOCAL INTELLIGENCE</span></div>
        <span className="offline-chip"><ShieldCheck size={10} aria-hidden="true" />离线演示</span>
        <button type="button" className="icon-button" aria-label="收起控制面板" onClick={() => setExpanded(false)}>
          <ChevronDown size={15} aria-hidden="true" />
        </button>
      </header>

      {error && (
        <div className="command-error" role="alert">
          <span>{error}</span>
          <button type="button" onClick={() => clearError(null)}>关闭</button>
        </div>
      )}

      <div className="balance-grid">
        <AgentSection />
        <QuotaSection />
      </div>

      {privacyOpen ? <PrivacyInspector /> : <MockScenarioPanel />}
      <DockControls />
    </motion.aside>
  );
}
