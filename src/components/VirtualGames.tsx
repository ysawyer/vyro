import { useEffect, useRef, useState } from "react";
import { useVirtualizer } from "@tanstack/react-virtual";
import type { Game } from "../types";
import { GameCard } from "./GameCard";
import { CoverArt } from "./CoverArt";
import { useApp } from "../stores/app";
import { platformName } from "../utils/platforms";
import { formatDate, formatPlaytime } from "../utils/format";

const GAP = 20;
const PAD = 24;

export function VirtualGames({ games, mode, cardSize }: { games: Game[]; mode: "grid" | "list"; cardSize: number }) {
  const parentRef = useRef<HTMLDivElement>(null);
  const [width, setWidth] = useState(900);

  useEffect(() => {
    const el = parentRef.current;
    if (!el) return;
    const ro = new ResizeObserver(([entry]) => setWidth(entry.contentRect.width));
    ro.observe(el);
    return () => ro.disconnect();
  }, []);

  const cols = mode === "grid" ? Math.max(1, Math.floor((width - PAD * 2 + GAP) / (cardSize + GAP))) : 1;
  const cardW = mode === "grid" ? (width - PAD * 2 - (cols - 1) * GAP) / cols : 0;
  const rowH = mode === "grid" ? cardW * 1.5 + 52 + GAP : 60;
  const rows = Math.ceil(games.length / cols);

  const virt = useVirtualizer({
    count: rows,
    getScrollElement: () => parentRef.current,
    estimateSize: () => rowH,
    overscan: 3,
  });
  useEffect(() => { virt.measure(); }, [rowH, mode]); // eslint-disable-line react-hooks/exhaustive-deps

  return (
    <div ref={parentRef} className="h-full overflow-y-auto">
      <div style={{ height: virt.getTotalSize() + PAD, position: "relative" }}>
        {virt.getVirtualItems().map((vr) => (
          <div
            key={vr.key}
            style={{ position: "absolute", top: 0, left: 0, width: "100%", height: rowH, transform: `translateY(${vr.start + PAD}px)` }}
          >
            {mode === "grid" ? (
              <div className="flex" style={{ gap: GAP, paddingInline: PAD }}>
                {games.slice(vr.index * cols, vr.index * cols + cols).map((g) => (
                  <GameCard key={g.id} game={g} width={cardW} />
                ))}
              </div>
            ) : (
              <ListRow game={games[vr.index]} />
            )}
          </div>
        ))}
      </div>
    </div>
  );
}

function ListRow({ game }: { game: Game }) {
  const navigate = useApp((s) => s.navigate);
  const play = useApp((s) => s.play);
  return (
    <div
      onClick={() => navigate({ page: "game", id: game.id })}
      className="mx-6 flex h-14 cursor-pointer items-center gap-4 rounded-md px-3 hover:bg-surface"
    >
      <CoverArt title={game.title} path={game.coverPath} className="h-11 w-8 shrink-0 rounded-sm" />
      <div className="min-w-0 flex-1">
        <div className="truncate font-medium">{game.title}</div>
        <div className="text-xs text-muted">{platformName(game.platform)}{game.installed ? "" : " (not installed)"}</div>
      </div>
      <div className="hidden w-28 text-right text-sm text-muted md:block">{formatPlaytime(game.playtimeSeconds)}</div>
      <div className="hidden w-32 text-right text-sm text-muted lg:block">{formatDate(game.lastPlayed)}</div>
      <button
        className="btn"
        disabled={!game.installed}
        onClick={(e) => { e.stopPropagation(); play(game.id); }}
      >
        Play
      </button>
    </div>
  );
}
