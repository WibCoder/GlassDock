import { useState } from "react";
import { Check, X } from "lucide-react";
import { commands } from "../lib/native";

export function ApprovalControls({ sessionId, compact = false }: { sessionId: string; compact?: boolean }) {
  const [pending, setPending] = useState<"allow" | "deny" | null>(null);

  const respond = async (approved: boolean) => {
    setPending(approved ? "allow" : "deny");
    await commands.respondToApproval(sessionId, approved);
    setPending(null);
  };

  return (
    <div className={`approval-controls ${compact ? "approval-controls-compact" : ""}`} onClick={(event) => event.stopPropagation()}>
      <button
        type="button"
        className="approval-button approval-allow"
        disabled={pending !== null}
        onClick={() => void respond(true)}
        aria-label="Allow Mock Codex action"
      >
        <Check size={13} aria-hidden="true" />
        {pending === "allow" ? "…" : "Allow"}
      </button>
      <button
        type="button"
        className="approval-button approval-deny"
        disabled={pending !== null}
        onClick={() => void respond(false)}
        aria-label="Deny Mock Codex action"
      >
        <X size={13} aria-hidden="true" />
        {pending === "deny" ? "…" : "Deny"}
      </button>
    </div>
  );
}
