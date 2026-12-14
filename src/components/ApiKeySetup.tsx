import { useState } from "react";
import { KeyRound } from "lucide-react";
import { api, errorText } from "../lib/api";
import { useApp } from "../stores/app";
import { Logo } from "./Logo";

export function ApiKeySetup() {
  const completeSetup = useApp((s) => s.completeSetup);
  const [key, setKey] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const submit = async () => {
    setBusy(true);
    setError(null);
    try {
      await api.saveApiKey(key);
      await completeSetup();
    } catch (e) {
      setError(errorText(e));
      setBusy(false);
    }
  };

  return (
    <div className="flex h-full items-center justify-center bg-bg p-8">
      <form
        className="w-full max-w-lg rounded-xl border border-line bg-bg2 p-8 shadow-2xl"
        onSubmit={(e) => { e.preventDefault(); if (key.trim() && !busy) submit(); }}
      >
        <div className="mb-5 flex items-center gap-3"><Logo size={30} /><span className="text-xl font-semibold tracking-wide">VYRO</span></div>
        <h1 className="mb-2 text-2xl font-semibold">Connect SteamGridDB</h1>
        <p className="mb-5 leading-relaxed text-muted">
          VYRO uses SteamGridDB to download cover art for your games. You need a free API key before you can continue.
        </p>
        <ol className="mb-6 list-decimal space-y-1.5 pl-5 text-sm text-[#cfd5e1]">
          <li>Sign in to SteamGridDB (a Steam login works).</li>
          <li>Open your API preferences and copy the key.</li>
          <li>Paste it below.</li>
        </ol>
        <button
          type="button"
          className="btn mb-5"
          onClick={() => api.openExternal("https://www.steamgriddb.com/profile/preferences/api").catch((e) => setError(errorText(e)))}
        >
          Open SteamGridDB API preferences
        </button>
        <label className="mb-1 block text-xs text-muted" htmlFor="sgdb-key">API key</label>
        <div className="relative">
          <KeyRound size={16} className="pointer-events-none absolute left-3 top-1/2 -translate-y-1/2 text-muted" />
          <input
            id="sgdb-key"
            className="field pl-9"
            type="password"
            autoComplete="off"
            autoFocus
            value={key}
            onChange={(e) => setKey(e.target.value)}
            placeholder="Paste your key"
          />
        </div>
        {error && <p role="alert" className="mt-3 text-sm text-[#ff8f88]">{error}</p>}
        <button type="submit" className="btn btn-primary mt-6 w-full justify-center py-2.5" disabled={!key.trim() || busy}>
          {busy ? "Checking your key…" : "Verify and continue"}
        </button>
        <p className="mt-3 text-xs text-muted">The key is checked with SteamGridDB and stored only on this PC.</p>
      </form>
    </div>
  );
}
