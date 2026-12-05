import { Activity, ArrowLeftRight, Gauge, Moon, ShieldCheck } from "lucide-react";
import { commands } from "../lib/native";
import { useDockStore } from "../store/dockStore";
import type { MockScenario } from "../types/schema";

const scenarios: { id: MockScenario; label: string; icon: typeof Activity }[] = [
  { id: "live", label: "正常实时", icon: Activity },
  { id: "codex-approval", label: "Codex 审批", icon: ShieldCheck },
  { id: "antigravity-low", label: "AGY 低额度", icon: Gauge },
  { id: "magpie-failover", label: "Magpie 切池", icon: ArrowLeftRight },
  { id: "sleep", label: "静默休眠", icon: Moon },
];

export function MockScenarioPanel() {
  const active = useDockStore((state) => state.snapshot.activeScenario);

  return (
    <section className="mock-panel" aria-labelledby="mock-heading">
      <div className="mock-heading-row">
        <h2 id="mock-heading">离线场景演练</h2>
        <span>模拟数据 · 不影响真实账号</span>
      </div>
      <div className="scenario-grid">
        {scenarios.map(({ id, label, icon: Icon }) => (
          <button
            type="button"
            key={id}
            className="scenario-button"
            aria-pressed={active === id}
            onClick={() => void commands.applyScenario(id)}
          >
            <Icon size={12} aria-hidden="true" />
            {label}
          </button>
        ))}
      </div>
    </section>
  );
}
