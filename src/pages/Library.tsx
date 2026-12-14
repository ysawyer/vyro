import { useMemo } from "react";
import { ScanSearch } from "lucide-react";
import { VirtualGames } from "../components/VirtualGames";
import { filterAndSort, useApp } from "../stores/app";
import type { LibraryFilter } from "../types";

export function Library({ filter }: { filter: LibraryFilter }) {
  const { games, search, platformFilter, showHidden, sort, viewMode, cardSize, runScan, busy } = useApp();
  const list = useMemo(
    () => filterAndSort(games, { filter, search, platform: platformFilter, showHidden, sort }),
    [games, filter, search, platformFilter, showHidden, sort],
  );

  if (list.length === 0) {
    const emptyLibrary = games.length === 0;
    return (
      <div className="flex h-full flex-col items-center justify-center gap-3 text-center">
        <p className="text-lg font-medium">{emptyLibrary ? "No games yet" : "No games match"}</p>
        <p className="max-w-sm text-muted">
          {emptyLibrary
            ? "Scan your launchers or add a game by hand."
            : search ? `Nothing matches "${search}".` : "Try another filter, or check the platform filter."}
        </p>
        {emptyLibrary && (
          <button className="btn btn-primary" disabled={!!busy} onClick={() => runScan()}><ScanSearch size={16} /> Scan for games</button>
        )}
      </div>
    );
  }
  return <VirtualGames games={list} mode={viewMode} cardSize={cardSize} />;
}
