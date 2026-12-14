import { getCurrentWindow } from "@tauri-apps/api/window";
import { Minus, Square, X } from "lucide-react";
import { Logo } from "./Logo";

const win = () => getCurrentWindow();

export function TitleBar() {
  return (
    <div data-tauri-drag-region className="flex h-9 shrink-0 items-center justify-between border-b border-line bg-bg2 pl-3">
      <div data-tauri-drag-region className="flex items-center gap-2 text-sm font-semibold tracking-wide">
        <Logo size={16} /> VYRO
      </div>
      <div className="flex h-full">
        <button aria-label="Minimize" onClick={() => win().minimize()} className="flex w-11 items-center justify-center text-muted hover:bg-surface hover:text-fg"><Minus size={15} /></button>
        <button aria-label="Maximize" onClick={() => win().toggleMaximize()} className="flex w-11 items-center justify-center text-muted hover:bg-surface hover:text-fg"><Square size={12} /></button>
        <button aria-label="Close" onClick={() => win().close()} className="flex w-11 items-center justify-center text-muted hover:bg-[#c0392b] hover:text-white"><X size={16} /></button>
      </div>
    </div>
  );
}
