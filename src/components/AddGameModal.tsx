import { useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { api, errorText } from "../lib/api";
import { useApp } from "../stores/app";
import { Field, Modal } from "./Modal";

export function AddGameModal({ open: isOpen, onClose }: { open: boolean; onClose: () => void }) {
  const [exe, setExe] = useState("");
  const [title, setTitle] = useState("");
  const [args, setArgs] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);
  const { refreshGames, navigate, notify } = useApp();

  const browse = async () => {
    const picked = await open({ multiple: false, filters: [{ name: "Programs", extensions: ["exe", "bat", "cmd"] }] });
    if (typeof picked === "string") setExe(picked);
  };

  const submit = async () => {
    setSaving(true);
    setError(null);
    try {
      const game = await api.addStandalone({ exePath: exe, title: title || undefined, args: args || undefined });
      await refreshGames();
      notify("info", `${game.title} added to your library.`);
      setExe(""); setTitle(""); setArgs("");
      onClose();
      navigate({ page: "game", id: game.id });
    } catch (e) {
      setError(errorText(e));
    } finally {
      setSaving(false);
    }
  };

  return (
    <Modal open={isOpen} title="Add a game" onClose={onClose}>
      <p className="mb-4 text-sm text-muted">
        Games from Steam, Epic and GOG are found by scanning. Use this for anything else.
      </p>
      <Field label="Game executable">
        <div className="flex gap-2">
          <input className="field" value={exe} onChange={(e) => setExe(e.target.value)} placeholder="C:\Games\MyGame\game.exe" />
          <button className="btn" onClick={browse}>Browse</button>
        </div>
      </Field>
      <Field label="Title" hint="Defaults to the file name.">
        <input className="field" value={title} onChange={(e) => setTitle(e.target.value)} />
      </Field>
      <Field label="Launch arguments">
        <input className="field" value={args} onChange={(e) => setArgs(e.target.value)} placeholder="-windowed" />
      </Field>
      {error && <p role="alert" className="mb-3 text-sm text-[#ff8f88]">{error}</p>}
      <div className="flex justify-end gap-2">
        <button className="btn" onClick={onClose}>Cancel</button>
        <button className="btn btn-primary" disabled={!exe.trim() || saving} onClick={submit}>Add to library</button>
      </div>
    </Modal>
  );
}
