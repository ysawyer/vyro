import { create } from "zustand";
import { listen } from "@tauri-apps/api/event";
import { api, errorText } from "../lib/api";
import { applyWindowIcon } from "../lib/icon";
import type { Collection, Game, LibraryFilter, Route, SortKey, ViewMode } from "../types";

interface Notice { kind: "error" | "info"; text: string }

interface AppStore {
  games: Game[];
  collections: Collection[];
  loaded: boolean;
  hasApiKey: boolean | null;
  playing: number[];
  route: Route;
  history: Route[];
  search: string;
  platformFilter: string;
  showHidden: boolean;
  sort: SortKey;
  viewMode: ViewMode;
  cardSize: number;
  accent: string;
  sidebarCollapsed: boolean;
  notice: Notice | null;
  busy: string | null;

  init: () => Promise<void>;
  refreshGames: () => Promise<void>;
  refreshCollections: () => Promise<void>;
  navigate: (r: Route) => void;
  back: () => void;
  setSearch: (s: string) => void;
  setPlatformFilter: (p: string) => void;
  setShowHidden: (v: boolean) => void;
  setSort: (s: SortKey) => void;
  setViewMode: (v: ViewMode) => void;
  setCardSize: (n: number) => void;
  setAccent: (c: string) => void;
  toggleSidebar: () => void;
  notify: (kind: Notice["kind"], text: string) => void;
  patchGame: (g: Game) => void;
  play: (id: number) => Promise<void>;
  runScan: (only?: string[]) => Promise<void>;
  downloadCovers: () => Promise<void>;
  installGame: (id: number) => Promise<void>;
  completeSetup: () => Promise<void>;
}

let initialized = false;
let noticeTimer: ReturnType<typeof setTimeout> | undefined;
const save = (key: string, value: string) => {
  api.setPreference(key, value).catch(() => {});
};
const applyAccent = (c: string) => document.documentElement.style.setProperty("--accent", c);

export const useApp = create<AppStore>()((set, get) => ({
  games: [],
  collections: [],
  loaded: false,
  hasApiKey: null,
  playing: [],
  route: { page: "home" },
  history: [],
  search: "",
  platformFilter: "all",
  showHidden: false,
  sort: "name",
  viewMode: "grid",
  cardSize: 180,
  accent: "#e8a547",
  sidebarCollapsed: false,
  notice: null,
  busy: null,

  init: async () => {
    if (initialized) return;
    initialized = true;
    try {
      const prefs = await api.getPreferences();
      if (prefs.accent) applyAccent(prefs.accent);
      applyWindowIcon(prefs.accent ?? get().accent);
      set({ hasApiKey: await api.apiKeyStatus() });
      set({
        accent: prefs.accent ?? get().accent,
        viewMode: (prefs.view_mode as ViewMode) ?? "grid",
        cardSize: prefs.card_size ? Number(prefs.card_size) : 180,
        sort: (prefs.sort as SortKey) ?? "name",
        sidebarCollapsed: prefs.sidebar_collapsed === "1",
      });
      await Promise.all([get().refreshGames(), get().refreshCollections()]);
    } catch (e) {
      get().notify("error", errorText(e));
    }
    set({ loaded: true });
    await listen<{ gameId: number; active: boolean }>("session-state", (ev) => {
      const { gameId, active } = ev.payload;
      set((s) => ({
        playing: active
          ? s.playing.includes(gameId) ? s.playing : [...s.playing, gameId]
          : s.playing.filter((id) => id !== gameId),
      }));
      if (!active) get().refreshGames();
    });
  },

  refreshGames: async () => set({ games: await api.listGames() }),
  refreshCollections: async () => set({ collections: await api.listCollections() }),

  navigate: (r) => set((s) => ({ route: r, history: [...s.history.slice(-20), s.route] })),
  back: () =>
    set((s) => {
      const prev = s.history[s.history.length - 1];
      return prev ? { route: prev, history: s.history.slice(0, -1) } : { route: { page: "home" } };
    }),

  setSearch: (search) => set({ search }),
  setPlatformFilter: (platformFilter) => set({ platformFilter }),
  setShowHidden: (showHidden) => set({ showHidden }),
  setSort: (sort) => { set({ sort }); save("sort", sort); },
  setViewMode: (viewMode) => { set({ viewMode }); save("view_mode", viewMode); },
  setCardSize: (cardSize) => { set({ cardSize }); save("card_size", String(cardSize)); },
  setAccent: (accent) => { applyAccent(accent); applyWindowIcon(accent); set({ accent }); save("accent", accent); },
  toggleSidebar: () => {
    const v = !get().sidebarCollapsed;
    set({ sidebarCollapsed: v });
    save("sidebar_collapsed", v ? "1" : "0");
  },

  notify: (kind, text) => {
    clearTimeout(noticeTimer);
    set({ notice: { kind, text } });
    noticeTimer = setTimeout(() => set({ notice: null }), 6000);
  },

  patchGame: (g) => set((s) => ({ games: s.games.map((x) => (x.id === g.id ? g : x)) })),

  play: async (id) => {
    try {
      await api.launch(id);
    } catch (e) {
      get().notify("error", errorText(e));
    }
  },

  runScan: async (only) => {
    if (get().busy) return;
    set({ busy: "Scanning your platforms" });
    try {
      const report = await api.scan(only);
      await get().refreshGames();
      const detected = report.platforms.filter((p) => p.detected);
      const errors = report.platforms.filter((p) => p.error);
      if (errors.length) get().notify("error", `${errors[0].name}: ${errors[0].error}`);
      else if (detected.length === 0) get().notify("info", "No supported launchers were found on this PC.");
      else get().notify("info", `Scan finished: ${report.added} new game${report.added === 1 ? "" : "s"} added.`);
    } catch (e) {
      get().notify("error", errorText(e));
    } finally {
      set({ busy: null });
    }
  },

  downloadCovers: async () => {
    if (get().busy) return;
    set({ busy: "Downloading covers" });
    try {
      const r = await api.fetchMissingArtwork();
      await get().refreshGames();
      if (r.updated === 0 && r.failed === 0) get().notify("info", "Every game already has a cover.");
      else get().notify(r.failed && !r.updated ? "error" : "info",
        `${r.updated} cover${r.updated === 1 ? "" : "s"} downloaded.${r.failed ? ` ${r.failed} had no match.` : ""}${r.firstError && !r.updated ? " " + r.firstError : ""}`);
    } catch (e) {
      get().notify("error", errorText(e));
    } finally {
      set({ busy: null });
    }
  },

  installGame: async (id) => {
    try {
      await api.installGame(id);
      get().notify("info", "Install opened in the game's launcher. When it finishes, scan again so VYRO picks it up.");
    } catch (e) {
      get().notify("error", errorText(e));
    }
  },

  completeSetup: async () => {
    set({ hasApiKey: true });
    await get().runScan();
    await get().downloadCovers();
  },
}));

export function filterAndSort(
  games: Game[],
  o: { filter: LibraryFilter; search: string; platform: string; showHidden: boolean; sort: SortKey },
): Game[] {
  const q = o.search.trim().toLowerCase();
  let list = games.filter((g) => {
    if (g.hidden && !o.showHidden) return false;
    if (o.platform !== "all" && g.platform !== o.platform) return false;
    if (o.filter === "installed" && !g.installed) return false;
    if (o.filter === "favorites" && !g.favorite) return false;
    if (o.filter === "recent" && !g.lastPlayed) return false;
    if (q && !g.title.toLowerCase().includes(q)) return false;
    return true;
  });
  const sort = o.filter === "recent" && o.sort === "name" ? "recent" : o.sort;
  list = [...list].sort((a, b) => {
    switch (sort) {
      case "recent": return (b.lastPlayed ?? "").localeCompare(a.lastPlayed ?? "");
      case "playtime": return b.playtimeSeconds - a.playtimeSeconds;
      case "added": return b.dateAdded.localeCompare(a.dateAdded);
      default: return a.title.localeCompare(b.title, undefined, { sensitivity: "base" });
    }
  });
  return list;
}
