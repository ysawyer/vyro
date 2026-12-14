export interface Game {
  id: number;
  title: string;
  platform: string;
  platformId: string | null;
  description: string | null;
  developer: string | null;
  publisher: string | null;
  releaseDate: string | null;
  genres: string | null;
  installDir: string | null;
  exePath: string | null;
  launchKind: "exe" | "uri";
  launchTarget: string;
  launchArgs: string;
  workingDir: string | null;
  envVars: string;
  installed: boolean;
  favorite: boolean;
  hidden: boolean;
  playtimeSeconds: number;
  lastPlayed: string | null;
  dateAdded: string;
  rating: number | null;
  notes: string | null;
  coverPath: string | null;
  coverLocked: boolean;
  metadataSource: string | null;
}

export interface GamePatch {
  title?: string;
  description?: string;
  developer?: string;
  publisher?: string;
  releaseDate?: string;
  genres?: string;
  notes?: string;
  launchArgs?: string;
  workingDir?: string;
  envVars?: string;
  launchTarget?: string;
}

export interface Collection {
  id: number;
  name: string;
  description: string | null;
  createdAt: string;
  gameCount: number;
}

export interface PlaySession {
  id: number;
  gameId: number;
  startedAt: string;
  endedAt: string | null;
  durationSeconds: number;
  isOpen: boolean;
}

export interface ActivityEntry {
  id: number;
  ts: string;
  kind: string;
  level: "info" | "warn" | "error";
  message: string;
}

export interface PlatformStatus {
  id: string;
  name: string;
  supported: boolean;
  detected: boolean;
  location: string | null;
  gameCount: number;
}

export interface PlatformScan {
  id: string;
  name: string;
  detected: boolean;
  found: number;
  added: number;
  error: string | null;
}

export interface ScanReport {
  platforms: PlatformScan[];
  added: number;
}

export interface ArtworkSummary {
  updated: number;
  failed: number;
  firstError: string | null;
}

export interface AppInfo {
  version: string;
  dataDir: string;
}

export type LibraryFilter = "all" | "installed" | "favorites" | "recent";
export type SortKey = "name" | "recent" | "playtime" | "added";
export type ViewMode = "grid" | "list";

export type Route =
  | { page: "home" }
  | { page: "library"; filter: LibraryFilter }
  | { page: "game"; id: number }
  | { page: "collections"; id?: number }
  | { page: "platforms" }
  | { page: "activity" }
  | { page: "settings" };
