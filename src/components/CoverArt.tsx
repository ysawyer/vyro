import { useState } from "react";
import { convertFileSrc } from "@tauri-apps/api/core";
import { hueFor, initials } from "../utils/format";

export function CoverArt({ title, path, className = "" }: { title: string; path: string | null; className?: string }) {
  const [failed, setFailed] = useState(false);
  if (path && !failed) {
    return (
      <img
        src={convertFileSrc(path)}
        alt=""
        loading="lazy"
        decoding="async"
        draggable={false}
        onError={() => setFailed(true)}
        className={`object-cover ${className}`}
      />
    );
  }
  const h = hueFor(title);
  return (
    <div
      aria-hidden
      className={`flex items-center justify-center font-semibold tracking-wide text-white/70 ${className}`}
      style={{ background: `linear-gradient(160deg, hsl(${h} 30% 24%), hsl(${(h + 45) % 360} 28% 13%))`, fontSize: "clamp(18px, 3vw, 34px)" }}
    >
      {initials(title)}
    </div>
  );
}
