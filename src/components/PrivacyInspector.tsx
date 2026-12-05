import { Check, LockKeyhole, ShieldCheck, WifiOff, X } from "lucide-react";
import { commands } from "../lib/native";
import { useDockStore } from "../store/dockStore";
import type { FullscreenBehavior } from "../types/schema";

export function PrivacyInspector() {
  const network = useDockStore((state) => state.snapshot.network);
  const behavior = useDockStore((state) => state.settings.fullscreenBehavior);
  const setPrivacyOpen = useDockStore((state) => state.setPrivacyOpen);

  return (
    <section className="privacy-panel" aria-labelledby="privacy-heading">
      <div className="privacy-heading-row">
        <span className="privacy-emblem"><ShieldCheck size={16} aria-hidden="true" /></span>
        <div>
          <h2 id="privacy-heading">Privacy Inspector</h2>
          <p>玻璃盒零信任 · 所有状态可验证</p>
        </div>
        <button type="button" className="icon-button" aria-label="关闭 Privacy Inspector" onClick={() => setPrivacyOpen(false)}>
          <X size={14} aria-hidden="true" />
        </button>
      </div>

      <div className="offline-proof">
        <WifiOff size={16} aria-hidden="true" />
        <div><strong>离线 Mock 模式</strong><span>运行时没有外网请求</span></div>
        <span className="tabular proof-count">0 outbound calls</span>
      </div>

      <div className="privacy-facts">
        <span><Check size={11} aria-hidden="true" />代码 / Prompt 不落盘</span>
        <span><Check size={11} aria-hidden="true" />无遥测与崩溃上传</span>
        <span><LockKeyhole size={11} aria-hidden="true" />M1 不读取任何凭证</span>
      </div>

      <div className="fullscreen-setting">
        <label htmlFor="fullscreen-behavior">全屏应用或游戏时</label>
        <select
          id="fullscreen-behavior"
          value={behavior}
          onChange={(event) => void commands.setFullscreenBehavior(event.target.value as FullscreenBehavior)}
        >
          <option value="auto-hide">自动隐藏</option>
          <option value="mini-dot">缩成迷你点</option>
          <option value="stay-visible">保持可见</option>
        </select>
      </div>

      <div className="audit-log" aria-live="polite">
        <div className="audit-log-heading"><strong>Network Audit</strong><span className="tabular">{network.length} 条</span></div>
        {network.length === 0 ? (
          <p>审计记录为空。M1 没有加载网络客户端。</p>
        ) : (
          <ul>
            {network.map((entry) => <li key={entry.id}>{entry.method} {entry.domain} · {entry.statusCode}</li>)}
          </ul>
        )}
      </div>
    </section>
  );
}
