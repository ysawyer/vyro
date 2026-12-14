import { invoke } from "@tauri-apps/api/core";
import type {
  ActivityEntry, AppInfo, ArtworkSummary, Collection, Game, GamePatch,
  PlatformStatus, PlaySession, ScanReport,
} from "../types";

export const api = {
  listGames: () => invoke<Game[]>("list_games"),
  addStandalone: (input: { title?: string; exePath: string; args?: string; workingDir?: string }) =>
    invoke<Game>("add_standalone", { input }),
  updateGame: (id: number, patch: GamePatch) => invoke<Game>("update_game", { id, patch }),
  setFlag: (id: number, flag: "favorite" | "hidden", value: boolean) =>
    invoke<Game>("set_game_flag", { id, flag, value }),
  setRating: (id: number, rating: number | null) => invoke<Game>("set_rating", { id, rating }),
  removeGame: (id: number) => invoke<void>("remove_game", { id }),
  listSessions: (gameId: number) => invoke<PlaySession[]>("list_sessions", { gameId }),
  listActivity: () => invoke<ActivityEntry[]>("list_activity"),

  listCollections: () => invoke<Collection[]>("list_collections"),
  createCollection: (name: string) => invoke<void>("create_collection", { name }),
  deleteCollection: (id: number) => invoke<void>("delete_collection", { id }),
  addToCollection: (collectionId: number, gameId: number) =>
    invoke<void>("add_to_collection", { collectionId, gameId }),
  removeFromCollection: (collectionId: number, gameId: number) =>
    invoke<void>("remove_from_collection", { collectionId, gameId }),
  collectionGameIds: (collectionId: number) => invoke<number[]>("collection_game_ids", { collectionId }),
  collectionsForGame: (gameId: number) => invoke<number[]>("collections_for_game", { gameId }),

  scan: (only?: string[]) => invoke<ScanReport>("scan_platforms", { only: only ?? null }),
  platformStatus: () => invoke<PlatformStatus[]>("platform_status"),
  launch: (id: number) => invoke<void>("launch_game", { id }),

  fetchArtwork: (gameId: number) => invoke<Game>("fetch_artwork", { gameId }),
  fetchMissingArtwork: () => invoke<ArtworkSummary>("fetch_missing_artwork"),

  getPreferences: () => invoke<Record<string, string>>("get_preferences"),
  setPreference: (key: string, value: string) => invoke<void>("set_preference", { key, value }),
  saveApiKey: (key: string) => invoke<void>("save_api_key", { key }),
  installGame: (id: number) => invoke<void>("install_game", { id }),
  openExternal: (url: string) => invoke<void>("open_external", { url }),
  apiKeyStatus: () => invoke<boolean>("api_key_status"),
  appInfo: () => invoke<AppInfo>("app_info"),
  openDataDir: () => invoke<void>("open_data_dir"),
  backupDatabase: () => invoke<string>("backup_database"),
  clearArtworkCache: () => invoke<number>("clear_artwork_cache"),
};

export function errorText(e: unknown): string {
  if (typeof e === "string") return e;
  if (e instanceof Error) return e.message;
  return "Something went wrong";
}
