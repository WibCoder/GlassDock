import { ArrowRightLeft, Clock, RotateCcw } from "lucide-react";
import { formatCountdown, remainingPercent } from "../lib/format";
import { useDockStore } from "../store/dockStore";
import type { QuotaPool } from "../types/schema";
import { ProviderBadge } from "./ProviderBadge";

function QuotaCard({ pool }: { pool: QuotaPool }) {
  const now = useDockStore((state) => state.now);
  const remaining = remainingPercent(pool);
  const low = remaining <= 15;

  return (
    <article className={`quota-card ${low ? "is-low" : ""}`}>
      <ProviderBadge provider={pool.provider} small />
      <div className="quota-card-body">
        <div className="quota-card-heading">
          <strong>{pool.label}</strong>
          <span className={`quota-remaining tabular ${low ? "quota-low" : ""}`}>{Math.round(remaining)}% 剩余</span>
        </div>
        <div
          className="quota-track"
          role="progressbar"
          aria-label={`${pool.label} 剩余额度`}
          aria-valuemin={0}
          aria-valuemax={100}
          aria-valuenow={Math.round(remaining)}
        >
          <span style={{ inlineSize: `${remaining}%` }} />
        </div>
        <div className="quota-meta">
          <span>{pool.secondaryLabel ?? pool.source}</span>
          <span className="tabular"><RotateCcw size={10} aria-hidden="true" />{formatCountdown(pool.resetAt, now)}</span>
          {pool.estimatedMinutesLeft !== undefined && <span className="tabular">~{pool.estimatedMinutesLeft}m runway</span>}
        </div>
      </div>
    </article>
  );
}

export function QuotaSection() {
  const quotas = useDockStore((state) => state.snapshot.quotas);
  const routing = useDockStore((state) => state.snapshot.routing);

  return (
    <section className="dashboard-section quota-section" aria-labelledby="quota-heading">
      <div className="section-heading">
        <h2 id="quota-heading">额度雷达</h2>
        <span className="section-count"><Clock size={10} aria-hidden="true" />重置倒计时</span>
      </div>
      <div className="routing-card" data-failover={routing.failover}>
        <ArrowRightLeft size={13} aria-hidden="true" />
        <span className="routing-copy">
          <strong>Magpie · {routing.activePool}</strong>
          <span>{routing.failover ? `${routing.previousPool} → ${routing.activePool}` : `${routing.deduplicatedProviders} 个 Provider 已去重`}</span>
        </span>
        <span className="routing-state">{routing.failover ? "已切池" : "聚合中"}</span>
      </div>
      <div className="section-scroll quota-list">
        {quotas.length === 0 && <p className="empty-state">暂无 Mock 额度</p>}
        {quotas.map((pool) => <QuotaCard key={pool.id} pool={pool} />)}
      </div>
    </section>
  );
}
