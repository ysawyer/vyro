import { Play, ScanSearch } from "lucide-react";
import { useMemo } from "react";
import { CoverArt } from "../components/CoverArt";
import { GameCard } from "../components/GameCard";
import { useApp } from "../stores/app";
import { formatPlaytime } from "../utils/format";
import { platformName } from "../utils/platforms";

export function Home() {
  const { games, navigate, play, runScan, busy } = useApp();
  const visible = useMemo(() => games.filter((g) => !g.hidden), [games]);
  const recent = useMemo(
    () => visible.filter((g) => g.lastPlayed).sort((a, b) => (b.lastPlayed ?? "").localeCompare(a.lastPlayed ?? "")).slice(0, 10),
    [visible],
  );
  const added = useMemo(() => [...visible].sort((a, b) => b.dateAdded.localeCompare(a.dateAdded)).slice(0, 10), [visible]);
  const total = visible.reduce((n, g) => n + g.playtimeSeconds, 0);
  const installed = visible.filter((g) => g.installed).length;

  if (visible.length === 0) {
    return (
      <div className="flex h-full flex-col items-center justify-center gap-4 p-10 text-center">
        <h2 className="text-2xl font-semibold">Your library is empty</h2>
        <p className="max-w-md text-muted">
          VYRO can find games installed through Steam, Epic Games and GOG. Games from anywhere else can be added by hand.
        </p>
        <div className="flex gap-3">
          <button className="btn btn-primary" disabled={!!busy} onClick={() => runScan()}><ScanSearch size={16} /> Scan for games</button>
          <button className="btn" onClick={() => navigate({ page: "platforms" })}>See supported platforms</button>
        </div>
      </div>
    );
  }

  const hero = recent[0] ?? added[0];

  return (
    <div className="h-full overflow-y-auto px-8 py-6">
      {hero && (
        <section className="relative mb-8 flex items-end gap-6 overflow-hidden rounded-xl border border-line bg-bg2 p-6">
          <CoverArt title={hero.title} path={hero.coverPath} className="absolute inset-0 h-full w-full scale-125 opacity-20 blur-2xl" />
          <CoverArt title={hero.title} path={hero.coverPath} className="relative h-48 w-32 shrink-0 rounded-md shadow-xl ring-1 ring-line" />
          <div className="relative min-w-0">
            <div className="mb-1 text-sm text-muted">{hero.lastPlayed ? "Pick up where you left off" : "Recently added"}</div>
            <h2 className="truncate text-3xl font-semibold">{hero.title}</h2>
            <div className="mt-1 text-sm text-muted">{platformName(hero.platform)}, {formatPlaytime(hero.playtimeSeconds)}</div>
            <div className="mt-4 flex gap-3">
              <button className="btn btn-primary" disabled={!hero.installed} onClick={() => play(hero.id)}><Play size={16} className="fill-current" /> Play</button>
              <button className="btn" onClick={() => navigate({ page: "game", id: hero.id })}>Details</button>
            </div>
          </div>
        </section>
      )}

      <p className="mb-8 text-sm text-muted">
        {visible.length} games, {installed} installed, {formatPlaytime(total)} played in total.
      </p>

      {recent.length > 0 && <Row title="Recently played" games={recent} />}
      <Row title="Recently added" games={added} />
    </div>
  );
}

function Row({ title, games }: { title: string; games: ReturnType<typeof useApp.getState>["games"] }) {
  return (
    <section className="mb-8">
      <h3 className="mb-3 text-base font-semibold">{title}</h3>
      <div className="flex gap-5 overflow-x-auto pb-3">
        {games.map((g) => <div key={g.id} className="shrink-0"><GameCard game={g} width={150} /></div>)}
      </div>
    </section>
  );
}
