import { useEffect, useState } from "react";
import { AlertTriangle, Info, OctagonAlert } from "lucide-react";
import { api, errorText } from "../lib/api";
import { useApp } from "../stores/app";
import type { ActivityEntry } from "../types";
import { formatDateTime } from "../utils/format";

export function Activity() {
  const [items, setItems] = useState<ActivityEntry[] | null>(null);
  const { notify, busy } = useApp();
  useEffect(() => {
    api.listActivity().then(setItems).catch((e) => notify("error", errorText(e)));
  }, [busy]); // eslint-disable-line react-hooks/exhaustive-deps

  if (!items) return <div className="p-8 text-muted">Loading…</div>;
  if (items.length === 0) return <div className="p-8 text-muted">Nothing has happened yet. Scans, launches and downloads show up here.</div>;
  return (
    <div className="h-full overflow-y-auto p-8">
      <ul className="max-w-3xl">
        {items.map((a) => (
          <li key={a.id} className="flex items-start gap-3 border-b border-line py-2.5">
            {a.level === "error" ? <OctagonAlert size={16} className="mt-0.5 shrink-0 text-[#ff8f88]" /> : a.level === "warn" ? <AlertTriangle size={16} className="mt-0.5 shrink-0 text-accent" /> : <Info size={16} className="mt-0.5 shrink-0 text-muted" />}
            <span className="flex-1">{a.message}</span>
            <time className="shrink-0 text-xs text-muted">{formatDateTime(a.ts)}</time>
          </li>
        ))}
      </ul>
    </div>
  );
}
