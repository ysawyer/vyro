import { useEffect, useState } from "react";
import { Check } from "lucide-react";
import { api, errorText } from "../lib/api";
import { useApp } from "../stores/app";
import type { AppInfo } from "../types";
import { ACCENTS } from "../utils/platforms";

const DOTS = "••••••••••••••••••••";

function Section({ title, children }: { title: string; children: React.ReactNode }) {
  return (
    <section className="mb-10 max-w-2xl">
      <h3 className="mb-4 border-b border-line pb-2 text-base font-semibold">{title}</h3>
      {children}
    </section>
  );
}

export function Settings() {
  const { accent, setAccent, cardSize, setCardSize, notify, refreshGames, runScan, downloadCovers, busy } = useApp();
  const [info, setInfo] = useState<AppInfo | null>(null);
  const [hasKey, setHasKey] = useState(true);
  const [changing, setChanging] = useState(false);
  const [key, setKey] = useState("");
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    api.appInfo().then(setInfo).catch(() => {});
    api.apiKeyStatus().then(setHasKey).catch(() => {});
  }, []);

  const guard = async (fn: () => Promise<void>) => {
    try { await fn(); } catch (e) { notify("error", errorText(e)); }
  };

  const saveKey = () => guard(async () => {
    setSaving(true);
    try {
      await api.saveApiKey(key);
      setKey(""); setChanging(false); setHasKey(true);
      notify("info", "API key verified and saved.");
    } finally { setSaving(false); }
  });

  return (
    <div className="h-full overflow-y-auto p-8">
      <Section title="Appearance">
        <div className="mb-5">
          <div className="mb-2 text-sm text-muted">Accent color (also colors the app icon)</div>
          <div className="flex gap-3">
            {ACCENTS.map((a) => (
              <button key={a.value} title={a.name} aria-label={a.name} onClick={() => setAccent(a.value)}
                className="flex h-8 w-8 items-center justify-center rounded-full"
                style={{ background: a.value, boxShadow: accent === a.value ? `0 0 0 2px var(--color-bg), 0 0 0 4px ${a.value}` : undefined }}>
                {accent === a.value && <Check size={16} color="#17110a" />}
              </button>
            ))}
          </div>
        </div>
        <label className="block text-sm text-muted">Cover size
          <input type="range" min={130} max={260} value={cardSize} onChange={(e) => setCardSize(Number(e.target.value))} className="mt-2 block w-64" />
        </label>
      </Section>

      <Section title="Library">
        <div className="mb-4 flex gap-3">
          <button className="btn" disabled={!!busy} onClick={() => runScan()}>Scan all platforms</button>
          <button className="btn" disabled={!!busy} onClick={() => downloadCovers()}>Download missing covers</button>
        </div>

        <div className="mb-1 text-sm text-muted">SteamGridDB API key</div>
        {changing || !hasKey ? (
          <div className="flex gap-2">
            <input className="field" type="password" autoComplete="off" autoFocus placeholder="Paste your new key" value={key} onChange={(e) => setKey(e.target.value)} aria-label="New SteamGridDB API key" />
            <button className="btn btn-primary" disabled={!key.trim() || saving} onClick={saveKey}>{saving ? "Checking…" : "Verify and save"}</button>
            {hasKey && <button className="btn" onClick={() => { setChanging(false); setKey(""); }}>Cancel</button>}
          </div>
        ) : (
          <div className="flex gap-2">
            <input className="field tracking-widest" readOnly value={DOTS} aria-label="SteamGridDB API key (hidden)" />
            <button className="btn" onClick={() => setChanging(true)}>Change</button>
          </div>
        )}
        <p className="mt-2 text-xs text-muted">The key is stored in VYRO's local database on this PC and is never shown again.</p>
      </Section>

      <Section title="Data">
        <p className="mb-3 break-all text-sm text-muted">Stored in {info?.dataDir ?? "…"}</p>
        <div className="flex flex-wrap gap-3">
          <button className="btn" onClick={() => guard(() => api.openDataDir())}>Open data folder</button>
          <button className="btn" onClick={() => guard(async () => notify("info", `Backup saved to ${await api.backupDatabase()}`))}>Back up database</button>
          <button className="btn" onClick={() => guard(async () => { const n = await api.clearArtworkCache(); await refreshGames(); notify("info", `Cleared ${n} cached cover${n === 1 ? "" : "s"}.`); })}>Clear cover cache</button>
        </div>
      </Section>

      <Section title="About">
        <p className="text-sm text-muted">VYRO {info?.version ?? ""}. Build status and known limitations are tracked in DEVELOPMENT_STATUS.md in the project repository.</p>
      </Section>
    </div>
  );
}
