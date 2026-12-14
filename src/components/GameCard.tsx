import { Heart, Play } from "lucide-react";
import type { Game } from "../types";
import { CoverArt } from "./CoverArt";
import { useApp } from "../stores/app";
import { platformName } from "../utils/platforms";
import { formatPlaytime } from "../utils/format";

export function GameCard({ game, width, onRemove }: { game: Game; width?: number; onRemove?: () => void }) {
  const navigate = useApp((s) => s.navigate);
  const play = useApp((s) => s.play);
  const playing = useApp((s) => s.playing.includes(game.id));
  return (
    <div style={width ? { width } : undefined} className="group min-w-0">
      <button
        onClick={() => navigate({ page: "game", id: game.id })}
        className="relative block w-full overflow-hidden rounded-md bg-surface text-left ring-1 ring-line transition group-hover:ring-accent/60"
        style={{ aspectRatio: "2 / 3" }}
        aria-label={game.title}
      >
        <CoverArt title={game.title} path={game.coverPath} className={`h-full w-full transition duration-200 group-hover:scale-[1.03] ${game.installed ? "" : "opacity-45 grayscale"}`} />
        {game.favorite && <Heart size={16} className="absolute right-2 top-2 fill-accent text-accent drop-shadow" />}
        {!game.installed && (
          <span className="absolute left-2 top-2 rounded bg-bg/80 px-1.5 py-0.5 text-xs text-muted">Not installed</span>
        )}
        {playing && <span className="absolute left-2 bottom-2 rounded bg-accent px-1.5 py-0.5 text-xs font-semibold text-[#17110a]">Playing</span>}
      </button>
      {game.installed && !playing && (
        <div className="relative">
          <button
            onClick={() => play(game.id)}
            title={`Play ${game.title}`}
            aria-label={`Play ${game.title}`}
            className="absolute -top-12 right-2 hidden h-9 w-9 items-center justify-center rounded-full bg-accent text-[#17110a] shadow-lg group-hover:flex"
          >
            <Play size={16} className="fill-current" />
          </button>
        </div>
      )}
      <div className="mt-2 px-0.5">
        <div className="truncate text-sm font-medium" title={game.title}>{game.title}</div>
        <div className="flex justify-between text-xs text-muted">
          <span className="truncate">{platformName(game.platform)}</span>
          {game.playtimeSeconds > 0 && <span className="ml-2 shrink-0">{formatPlaytime(game.playtimeSeconds)}</span>}
        </div>
        {onRemove && (
          <button onClick={onRemove} className="mt-1 text-xs text-muted hover:text-fg">Remove from collection</button>
        )}
      </div>
    </div>
  );
}
