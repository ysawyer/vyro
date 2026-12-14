import { useEffect, useState } from "react";
import { ScanSearch } from "lucide-react";
import { api, errorText } from "../lib/api";
import { useApp } from "../stores/app";
import type { PlatformStatus } from "../types";

export function Platforms() {
  const [items, setItems] = useState<PlatformStatus[]>([]);
  const { runScan, busy, games, notify } = useApp();

  useEffect(() => {
    api.platformStatus().then(setItems).catch((e) => notify("error", errorText(e)));
  }, [busy, games.length]); // eslint-disable-line react-hooks/exhaustive-deps

  const supported = items.filter((i) => i.supported);
  const planned = items.filter((i) => !i.supported);

  return (
    <div className="h-full overflow-y-auto p-8">
      <div className="mb-6 flex items-center justify-between">
        <p className="max-w-xl text-muted">VYRO reads each launcher's local files. It never asks for your launcher passwords.</p>
        <button className="btn btn-primary" disabled={!!busy} onClick={() => runScan()}><ScanSearch size={16} /> Scan all</button>
      </div>

      <div className="grid gap-4" style={{ gridTemplateColumns: "repeat(auto-fill, minmax(300px, 1fr))" }}>
        {supported.map((p) => (
          <div key={p.id} className="rounded-lg border border-line bg-bg2 p-4">
            <div className="flex items-center justify-between">
              <h3 className="font-semibold">{p.name}</h3>
              <span className={`text-xs ${p.detected ? "text-accent" : "text-muted"}`}>{p.id === "standalone" ? "Manual" : p.detected ? "Detected" : "Not found"}</span>
            </div>
            <div className="mt-1 text-sm text-muted">{p.gameCount} game{p.gameCount === 1 ? "" : "s"} in library</div>
            {p.location && <div className="mt-2 truncate text-xs text-muted" title={p.location}>{p.location}</div>}
            {p.id !== "standalone" && (
              <button className="btn mt-4" disabled={!p.detected || !!busy} onClick={() => runScan([p.id])}>Scan now</button>
            )}
          </div>
        ))}
      </div>

      <h3 className="mb-2 mt-10 text-base font-semibold">Not supported yet</h3>
      <p className="mb-3 text-sm text-muted">These are planned. Until they are built you can add their games by hand with Add game.</p>
      <div className="flex flex-wrap gap-2">
        {planned.map((p) => <span key={p.id} className="rounded-full border border-line px-3 py-1 text-sm text-muted">{p.name}</span>)}
      </div>
    </div>
  );
}
