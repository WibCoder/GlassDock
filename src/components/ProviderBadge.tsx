import { Bot, Braces, CircleGauge, Sparkles, Webhook } from "lucide-react";
import type { ProviderId } from "../types/schema";

export function ProviderBadge({ provider, small = false }: { provider: ProviderId; small?: boolean }) {
  const Icon = {
    codex: Bot,
    antigravity: Braces,
    "kimi-code": Sparkles,
    magpie: CircleGauge,
    custom: Webhook,
  }[provider];

  return (
    <span className={`provider-badge ${small ? "provider-badge-small" : ""}`} data-provider={provider} aria-hidden="true">
      <Icon size={small ? 12 : 15} strokeWidth={1.9} />
    </span>
  );
}
