export const PLATFORM_NAMES: Record<string, string> = {
  steam: "Steam",
  epic: "Epic Games",
  gog: "GOG",
  standalone: "Standalone",
};

export const platformName = (id: string) => PLATFORM_NAMES[id] ?? id;

export const ACCENTS = [
  { name: "Amber", value: "#e8a547" },
  { name: "Coral", value: "#ec7a6a" },
  { name: "Jade", value: "#4cc4a0" },
  { name: "Sky", value: "#5aa9f0" },
  { name: "Orchid", value: "#b58af0" },
  { name: "Rose", value: "#e879a8" },
];
