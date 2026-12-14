import { AnimatePresence, motion } from "framer-motion";
import { AlertTriangle, Info } from "lucide-react";
import { useApp } from "../stores/app";

export function Toast() {
  const notice = useApp((s) => s.notice);
  const busy = useApp((s) => s.busy);
  return (
    <div className="pointer-events-none fixed bottom-5 right-5 z-[60] flex flex-col items-end gap-2">
      {busy && (
        <div className="rounded-md border border-line bg-surface px-4 py-2 text-sm shadow-xl">{busy}…</div>
      )}
      <AnimatePresence>
        {notice && (
          <motion.div
            key={notice.text}
            role={notice.kind === "error" ? "alert" : "status"}
            initial={{ opacity: 0, y: 8 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0 }}
            className={`pointer-events-auto flex max-w-md items-start gap-2 rounded-md border bg-surface px-4 py-3 text-sm shadow-xl ${notice.kind === "error" ? "border-[#c2564f]" : "border-line"}`}
          >
            {notice.kind === "error" ? <AlertTriangle size={16} className="mt-0.5 shrink-0 text-[#ff8f88]" /> : <Info size={16} className="mt-0.5 shrink-0 text-accent" />}
            <span>{notice.text}</span>
          </motion.div>
        )}
      </AnimatePresence>
    </div>
  );
}
