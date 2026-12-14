import { useEffect, useState } from "react";
import { Download, Folder, Heart, ImageDown, Layers, Pencil, Play, Star, Trash2, EyeOff, Eye } from "lucide-react";
import { api, errorText } from "../lib/api";
import { CoverArt } from "../components/CoverArt";
import { Field, Modal } from "../components/Modal";
import { useApp } from "../stores/app";
import type { Game, GamePatch, PlaySession } from "../types";
import { formatDate, formatDateTime, formatPlaytime } from "../utils/format";
import { platformName } from "../utils/platforms";

export function GameDetail({ id }: { id: number }) {
  const { games, patchGame, play, installGame, notify, back, refreshGames, collections, refreshCollections } = useApp();
  const playing = useApp((s) => s.playing.includes(id));
  const game = games.find((g) => g.id === id);
  const [sessions, setSessions] = useState<PlaySession[]>([]);
  const [memberOf, setMemberOf] = useState<number[]>([]);
  const [editing, setEditing] = useState(false);
  const [confirmRemove, setConfirmRemove] = useState(false);
  const [menu, setMenu] = useState(false);
  const [fetching, setFetching] = useState(false);

  useEffect(() => {
    api.listSessions(id).then(setSessions).catch(() => {});
    api.collectionsForGame(id).then(setMemberOf).catch(() => {});
  }, [id, game?.playtimeSeconds]);

  if (!game) {
    return <div className="p-10 text-muted">This game is no longer in your library.</div>;
  }

  const run = async (fn: () => Promise<Game>) => {
    try { patchGame(await fn()); } catch (e) { notify("error", errorText(e)); }
  };

  const fetchCover = async () => {
    setFetching(true);
    try {
      patchGame(await api.fetchArtwork(game.id));
      notify("info", "Cover downloaded.");
    } catch (e) {
      notify("error", errorText(e));
    } finally {
      setFetching(false);
    }
  };

  const toggleCollection = async (cid: number) => {
    try {
      if (memberOf.includes(cid)) await api.removeFromCollection(cid, game.id);
      else await api.addToCollection(cid, game.id);
      setMemberOf(await api.collectionsForGame(game.id));
      await refreshCollections();
    } catch (e) {
      notify("error", errorText(e));
    }
  };

  const remove = async () => {
    try {
      await api.removeGame(game.id);
      await refreshGames();
      setConfirmRemove(false);
      back();
    } catch (e) {
      notify("error", errorText(e));
    }
  };

  const fact = (label: string, value: string | null | undefined) =>
    value ? (<div key={label}><dt className="text-xs text-muted">{label}</dt><dd className="mt-0.5 break-words">{value}</dd></div>) : null;

  return (
    <div className="relative h-full overflow-y-auto">
      <CoverArt title={game.title} path={game.coverPath} className="pointer-events-none absolute inset-x-0 top-0 h-80 w-full scale-110 opacity-15 blur-3xl" />
      <div className="relative mx-auto max-w-5xl px-8 py-8">
        <div className="flex gap-8">
          <CoverArt title={game.title} path={game.coverPath} className={`h-[330px] w-[220px] shrink-0 rounded-lg shadow-2xl ring-1 ring-line ${game.installed ? "" : "grayscale"}`} />
          <div className="min-w-0 flex-1">
            <h2 className="text-3xl font-semibold">{game.title}</h2>
            <div className="mt-1 text-sm text-muted">
              {platformName(game.platform)}, {game.installed ? "Installed" : "Not installed"}
            </div>

            <div className="mt-5 flex flex-wrap items-center gap-3">
              {game.installed ? (
                <button className="btn btn-primary px-6 py-2.5 text-base" disabled={playing} onClick={() => play(game.id)}>
                  <Play size={18} className="fill-current" /> {playing ? "Playing" : "Play"}
                </button>
              ) : (
                <button className="btn btn-primary px-6 py-2.5 text-base" onClick={() => installGame(game.id)}>
                  <Download size={18} /> Install
                </button>
              )}
              <button className="btn" onClick={() => run(() => api.setFlag(game.id, "favorite", !game.favorite))} aria-pressed={game.favorite}>
                <Heart size={16} className={game.favorite ? "fill-accent text-accent" : ""} /> {game.favorite ? "Favorited" : "Favorite"}
              </button>
              <div className="relative">
                <button className="btn" onClick={() => setMenu((m) => !m)} aria-expanded={menu}><Layers size={16} /> Collections</button>
                {menu && (
                  <div className="absolute left-0 top-11 z-20 w-56 rounded-lg border border-line bg-bg2 p-2 shadow-2xl">
                    {collections.length === 0 && <p className="p-2 text-sm text-muted">No collections yet. Create one on the Collections page.</p>}
                    {collections.map((c) => (
                      <label key={c.id} className="flex cursor-pointer items-center gap-2 rounded px-2 py-1.5 hover:bg-surface">
                        <input type="checkbox" checked={memberOf.includes(c.id)} onChange={() => toggleCollection(c.id)} /> {c.name}
                      </label>
                    ))}
                  </div>
                )}
              </div>
              <button className="btn" onClick={() => setEditing(true)}><Pencil size={16} /> Edit</button>
              <button className="btn" disabled={fetching || game.coverLocked} onClick={fetchCover}>
                <ImageDown size={16} /> {fetching ? "Fetching…" : "Fetch cover"}
              </button>
            </div>

            <div className="mt-5 flex items-center gap-1" role="group" aria-label="Your rating">
              {[1, 2, 3, 4, 5].map((n) => (
                <button key={n} aria-label={`${n} star${n > 1 ? "s" : ""}`} onClick={() => run(() => api.setRating(game.id, game.rating === n ? null : n))}>
                  <Star size={20} className={game.rating && n <= game.rating ? "fill-accent text-accent" : "text-muted"} />
                </button>
              ))}
            </div>

            {game.description && <p className="mt-5 max-w-2xl leading-relaxed text-[#cfd5e1]">{game.description}</p>}

            <dl className="mt-6 grid grid-cols-2 gap-x-8 gap-y-4 sm:grid-cols-3">
              {fact("Playtime", formatPlaytime(game.playtimeSeconds))}
              {fact("Last played", formatDate(game.lastPlayed))}
              {fact("Added", formatDate(game.dateAdded))}
              {fact("Developer", game.developer)}
              {fact("Publisher", game.publisher)}
              {fact("Release date", game.releaseDate)}
              {fact("Genres", game.genres)}
              {fact("Install folder", game.installDir)}
            </dl>
            {game.notes && <p className="mt-6 whitespace-pre-wrap rounded-md border border-line bg-bg2 p-3 text-sm">{game.notes}</p>}
          </div>
        </div>

        <section className="mt-10">
          <h3 className="mb-3 text-base font-semibold">Play sessions</h3>
          {sessions.length === 0 ? (
            <p className="text-sm text-muted">No sessions recorded yet. VYRO records time while a game started from VYRO is running.</p>
          ) : (
            <table className="w-full max-w-xl text-sm">
              <tbody>
                {sessions.slice(0, 10).map((s) => (
                  <tr key={s.id} className="border-b border-line">
                    <td className="py-2 text-muted">{formatDateTime(s.startedAt)}</td>
                    <td className="py-2 text-right">{s.isOpen ? "In progress" : formatPlaytime(s.durationSeconds)}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
        </section>

        <section className="mt-10 flex gap-3 border-t border-line pt-6">
          <button className="btn" onClick={() => run(() => api.setFlag(game.id, "hidden", !game.hidden))}>
            {game.hidden ? <><Eye size={16} /> Unhide</> : <><EyeOff size={16} /> Hide game</>}
          </button>
          <button className="btn btn-danger" onClick={() => setConfirmRemove(true)}><Trash2 size={16} /> Remove from VYRO</button>
          {game.installDir && <span className="ml-auto flex items-center gap-2 text-xs text-muted"><Folder size={14} /> {game.installDir}</span>}
        </section>
      </div>

      <EditModal game={game} open={editing} onClose={() => setEditing(false)} onSaved={(g) => { patchGame(g); setEditing(false); }} />

      <Modal open={confirmRemove} title="Remove from VYRO?" onClose={() => setConfirmRemove(false)}>
        <p className="mb-5 text-sm text-muted">
          This only removes {game.title} from your VYRO library. The game stays installed and your saves are not touched.
          {game.platform !== "standalone" && " A later scan will add it back."}
        </p>
        <div className="flex justify-end gap-2">
          <button className="btn" onClick={() => setConfirmRemove(false)}>Cancel</button>
          <button className="btn btn-primary" onClick={remove}>Remove from VYRO</button>
        </div>
      </Modal>
    </div>
  );
}

function EditModal({ game, open, onClose, onSaved }: { game: Game; open: boolean; onClose: () => void; onSaved: (g: Game) => void }) {
  const init = (): Required<GamePatch> => ({
    title: game.title, description: game.description ?? "", developer: game.developer ?? "", publisher: game.publisher ?? "",
    releaseDate: game.releaseDate ?? "", genres: game.genres ?? "", notes: game.notes ?? "", launchArgs: game.launchArgs,
    workingDir: game.workingDir ?? "", envVars: game.envVars, launchTarget: game.launchTarget,
  });
  const [form, setForm] = useState(init);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => { if (open) { setForm(init()); setError(null); } }, [open, game.id]); // eslint-disable-line react-hooks/exhaustive-deps
  const set = (k: keyof GamePatch) => (e: { target: { value: string } }) => setForm((f) => ({ ...f, [k]: e.target.value }));

  const save = async () => {
    try {
      const patch: GamePatch = { ...form };
      if (game.launchKind !== "exe") delete patch.launchTarget;
      onSaved(await api.updateGame(game.id, patch));
    } catch (e) {
      setError(errorText(e));
    }
  };

  return (
    <Modal open={open} title="Edit game" onClose={onClose} wide>
      <div className="grid grid-cols-2 gap-x-4">
        <div className="col-span-2"><Field label="Title"><input className="field" value={form.title} onChange={set("title")} /></Field></div>
        <Field label="Developer"><input className="field" value={form.developer} onChange={set("developer")} /></Field>
        <Field label="Publisher"><input className="field" value={form.publisher} onChange={set("publisher")} /></Field>
        <Field label="Release date"><input className="field" value={form.releaseDate} onChange={set("releaseDate")} placeholder="2024-05-17" /></Field>
        <Field label="Genres" hint="Separate with commas."><input className="field" value={form.genres} onChange={set("genres")} /></Field>
        <div className="col-span-2"><Field label="Description"><textarea className="field h-24" value={form.description} onChange={set("description")} /></Field></div>
        <div className="col-span-2"><Field label="Notes"><textarea className="field h-16" value={form.notes} onChange={set("notes")} /></Field></div>
        {game.launchKind === "exe" && (
          <div className="col-span-2"><Field label="Executable"><input className="field" value={form.launchTarget} onChange={set("launchTarget")} /></Field></div>
        )}
        <Field label="Launch arguments"><input className="field" value={form.launchArgs} onChange={set("launchArgs")} /></Field>
        <Field label="Working directory"><input className="field" value={form.workingDir} onChange={set("workingDir")} /></Field>
        <div className="col-span-2"><Field label="Environment variables" hint="One KEY=VALUE per line."><textarea className="field h-16 font-mono text-xs" value={form.envVars} onChange={set("envVars")} /></Field></div>
      </div>
      {game.launchKind === "uri" && (
        <p className="mb-3 text-xs text-muted">Launch arguments and environment variables apply to games started directly. Games started through {platformName(game.platform)} use that launcher's own settings.</p>
      )}
      {error && <p role="alert" className="mb-3 text-sm text-[#ff8f88]">{error}</p>}
      <div className="flex justify-end gap-2">
        <button className="btn" onClick={onClose}>Cancel</button>
        <button className="btn btn-primary" onClick={save}>Save changes</button>
      </div>
    </Modal>
  );
}
