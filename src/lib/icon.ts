import { getCurrentWindow } from "@tauri-apps/api/window";

/** Draws the VYRO mark in the given accent color and sets it as the window / taskbar icon. */
export async function applyWindowIcon(accent: string): Promise<void> {
  try {
    const size = 256;
    const canvas = document.createElement("canvas");
    canvas.width = size;
    canvas.height = size;
    const g = canvas.getContext("2d");
    if (!g) return;
    g.fillStyle = "#0b0d12";
    g.beginPath();
    g.roundRect(0, 0, size, size, 56);
    g.fill();
    const k = size / 32;
    const pts: [number, number][] = [[4, 6], [10.2, 6], [16, 19.5], [21.8, 6], [28, 6], [18.6, 26], [13.4, 26]];
    g.fillStyle = accent;
    g.beginPath();
    pts.forEach(([x, y], i) => (i === 0 ? g.moveTo(x * k, y * k) : g.lineTo(x * k, y * k)));
    g.closePath();
    g.fill();
    const blob: Blob | null = await new Promise((resolve) => canvas.toBlob(resolve, "image/png"));
    if (!blob) return;
    await getCurrentWindow().setIcon(new Uint8Array(await blob.arrayBuffer()));
  } catch {
    // The icon is cosmetic; never block the app on it.
  }
}
