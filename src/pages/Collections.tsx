import { useEffect, useMemo, useState } from "react";
import { Plus, Trash2 } from "lucide-react";
import { GameCard } from "../components/GameCard";
import { api, errorText } from "../lib/api";
import { useApp } from "../stores/app";

export function Collections({ selected }: { selected?: number }) {
  const { collections, games, refreshCollections, navigate, notify } = useApp();
  const [name, setName] = useState("");
  const [ids, setIds] = useState<number[]>([]);
  const current = collections.find((c) => c.id === selected);

  useEffect(() => {
    if (selected) api.collectionGameIds(selected).then(setIds).catch(() => setIds([]));
  }, [selected, collections]);

  const members = useMemo(() => ids.map((id) => games.find((g) => g.id === id)).filter((g) => !!g), [ids, games]);

  const create = async () => {
    try {
      await api.createCollection(name);
      setName("");
      await refreshCollections();
    } catch (e) {
      notify("error", errorText(e));
    }
  };

  return (
    <div className="flex h-full">
      <aside className="w-64 shrink-0 overflow-y-auto border-r border-line p-4">
        <form className="mb-4 flex gap-2" onSubmit={(e) => { e.preventDefault(); create(); }}>
          <input className="field" placeholder="New collection" value={name} onChange={(e) => setName(e.target.value)} aria-label="New collection name" />
          <button className="btn px-2.5" type="submit" disabled={!name.trim()} aria-label="Create collection"><Plus size={16} /></button>
        </form>
        {collections.length === 0 && <p className="text-sm text-muted">Group games however you like: Backlog, Co-op, Currently playing.</p>}
        {collections.map((c) => (
          <button
            key={c.id}
            onClick={() => navigate({ page: "collections", id: c.id })}
            className={`mb-1 flex w-full items-center justify-between rounded-md px-3 py-2 text-left ${c.id === selected ? "bg-surface" : "hover:bg-surface/60"}`}
          >
            <span className="truncate">{c.name}</span><span className="text-xs text-muted">{c.gameCount}</span>
          </button>
        ))}
      </aside>

      <section className="flex-1 overflow-y-auto p-6">
        {!current ? (
          <p className="text-muted">Select a collection, or create one. Add games to it from a game's page.</p>
        ) : (
          <>
            <div className="mb-5 flex items-center justify-between">
              <h2 className="text-xl font-semibold">{current.name}</h2>
              <button
                className="btn btn-danger"
                onClick={async () => {
                  try {
                    await api.deleteCollection(current.id);
                    await refreshCollections();
                    navigate({ page: "collections" });
                  } catch (e) { notify("error", errorText(e)); }
                }}
              >
                <Trash2 size={15} /> Delete collection
              </button>
            </div>
            {members.length === 0 ? (
              <p className="text-muted">Nothing here yet. Open a game and use Collections to add it.</p>
            ) : (
              <div className="grid gap-5" style={{ gridTemplateColumns: "repeat(auto-fill, minmax(150px, 1fr))" }}>
                {members.map((g) => g && (
                  <GameCard
                    key={g.id}
                    game={g}
                    onRemove={async () => {
                      try {
                        await api.removeFromCollection(current.id, g.id);
                        setIds((x) => x.filter((i) => i !== g.id));
                        await refreshCollections();
                      } catch (e) { notify("error", errorText(e)); }
                    }}
                  />
                ))}
              </div>
            )}
          </>
        )}
      </section>
    </div>
  );
}
