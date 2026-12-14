import { useEffect, useRef, useState } from "react";
import { ArrowLeft, Bell, LayoutGrid, List, Plus, Search, SlidersHorizontal } from "lucide-react";
import { useApp } from "../stores/app";
import { PLATFORM_NAMES } from "../utils/platforms";
import type { SortKey } from "../types";

const TITLES: Record<string, string> = {
  home: "Home", library: "Library", game: "Game", collections: "Collections",
  platforms: "Platforms", activity: "Activity", settings: "Settings",
};
const FILTER_TITLES = { all: "All games", installed: "Installed", favorites: "Favorites", recent: "Recently played" };

export function TopBar({ onAdd, unseenErrors }: { onAdd: () => void; unseenErrors: boolean }) {
  const s = useApp();
  const searchRef = useRef<HTMLInputElement>(null);
  const [filtersOpen, setFiltersOpen] = useState(false);

  useEffect(() => {
    const h = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        searchRef.current?.focus();
        searchRef.current?.select();
      }
    };
    window.addEventListener("keydown", h);
    return () => window.removeEventListener("keydown", h);
  }, []);

  const r = s.route;
  const title = r.page === "library" ? FILTER_TITLES[r.filter] : TITLES[r.page];
  const inLibrary = r.page === "library";

  return (
    <header className="flex h-14 shrink-0 items-center gap-3 border-b border-line px-5">
      {r.page === "game" && (
        <button onClick={s.back} aria-label="Back" className="rounded p-1.5 text-muted hover:bg-surface hover:text-fg"><ArrowLeft size={18} /></button>
      )}
      <h1 className="w-40 shrink-0 truncate text-base font-semibold">{title}</h1>

      <div className="relative mx-auto w-full max-w-md">
        <Search size={16} className="pointer-events-none absolute left-3 top-1/2 -translate-y-1/2 text-muted" />
        <input
          ref={searchRef}
          value={s.search}
          onChange={(e) => {
            s.setSearch(e.target.value);
            if (!inLibrary && e.target.value) s.navigate({ page: "library", filter: "all" });
          }}
          placeholder="Search your games (Ctrl+K)"
          className="field pl-9"
          aria-label="Search games"
        />
      </div>

      <div className="flex shrink-0 items-center gap-2">
        {inLibrary && (
          <>
            <select
              aria-label="Sort"
              value={s.sort}
              onChange={(e) => s.setSort(e.target.value as SortKey)}
              className="field w-auto"
            >
              <option value="name">Name</option>
              <option value="recent">Last played</option>
              <option value="playtime">Playtime</option>
              <option value="added">Date added</option>
            </select>
            <div className="relative">
              <button className="btn px-2.5" onClick={() => setFiltersOpen((o) => !o)} aria-label="Filters" aria-expanded={filtersOpen}>
                <SlidersHorizontal size={16} />
              </button>
              {filtersOpen && (
                <div className="absolute right-0 top-11 z-30 w-60 rounded-lg border border-line bg-bg2 p-3 shadow-2xl">
                  <label className="mb-1 block text-xs text-muted">Platform</label>
                  <select className="field mb-3" value={s.platformFilter} onChange={(e) => s.setPlatformFilter(e.target.value)}>
                    <option value="all">All platforms</option>
                    {Object.entries(PLATFORM_NAMES).map(([id, name]) => <option key={id} value={id}>{name}</option>)}
                  </select>
                  <label className="mb-3 flex items-center gap-2 text-sm">
                    <input type="checkbox" checked={s.showHidden} onChange={(e) => s.setShowHidden(e.target.checked)} /> Show hidden games
                  </label>
                  <label className="mb-1 block text-xs text-muted">Cover size</label>
                  <input type="range" min={130} max={260} value={s.cardSize} onChange={(e) => s.setCardSize(Number(e.target.value))} className="w-full" />
                </div>
              )}
            </div>
            <div className="flex overflow-hidden rounded-md border border-line">
              <button aria-label="Grid view" onClick={() => s.setViewMode("grid")} className={`p-2 ${s.viewMode === "grid" ? "bg-surface text-accent" : "text-muted"}`}><LayoutGrid size={16} /></button>
              <button aria-label="List view" onClick={() => s.setViewMode("list")} className={`p-2 ${s.viewMode === "list" ? "bg-surface text-accent" : "text-muted"}`}><List size={16} /></button>
            </div>
          </>
        )}
        <button className="btn btn-primary" onClick={onAdd}><Plus size={16} /> Add game</button>
        <button className="relative rounded p-2 text-muted hover:bg-surface hover:text-fg" aria-label="Activity" onClick={() => s.navigate({ page: "activity" })}>
          <Bell size={18} />
          {unseenErrors && <span className="absolute right-1.5 top-1.5 h-2 w-2 rounded-full bg-accent" />}
        </button>
      </div>
    </header>
  );
}
