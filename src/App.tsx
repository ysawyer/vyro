import { useEffect, useState } from "react";
import { Sidebar } from "./components/Sidebar";
import { TitleBar } from "./components/TitleBar";
import { TopBar } from "./components/TopBar";
import { AddGameModal } from "./components/AddGameModal";
import { Toast } from "./components/Toast";
import { ApiKeySetup } from "./components/ApiKeySetup";
import { api } from "./lib/api";
import { useApp } from "./stores/app";
import { Activity } from "./pages/Activity";
import { Collections } from "./pages/Collections";
import { GameDetail } from "./pages/GameDetail";
import { Home } from "./pages/Home";
import { Library } from "./pages/Library";
import { Platforms } from "./pages/Platforms";
import { Settings } from "./pages/Settings";

export default function App() {
  const route = useApp((s) => s.route);
  const loaded = useApp((s) => s.loaded);
  const hasApiKey = useApp((s) => s.hasApiKey);
  const notice = useApp((s) => s.notice);
  const init = useApp((s) => s.init);
  const [adding, setAdding] = useState(false);
  const [version, setVersion] = useState("");
  const [unseen, setUnseen] = useState(false);

  useEffect(() => {
    init();
    api.appInfo().then((i) => setVersion(i.version)).catch(() => {});
  }, [init]);

  useEffect(() => { if (notice?.kind === "error") setUnseen(true); }, [notice]);
  useEffect(() => { if (route.page === "activity") setUnseen(false); }, [route]);

  return (
    <div className="flex h-full flex-col bg-bg text-fg">
      <TitleBar />
      {loaded && hasApiKey === false ? (
        <div className="min-h-0 flex-1"><ApiKeySetup /></div>
      ) : (
      <div className="flex min-h-0 flex-1">
        <Sidebar version={version} />
        <main className="flex min-w-0 flex-1 flex-col">
          <TopBar onAdd={() => setAdding(true)} unseenErrors={unseen} />
          <div className="min-h-0 flex-1">
            {!loaded ? null : route.page === "home" ? <Home />
              : route.page === "library" ? <Library filter={route.filter} />
              : route.page === "game" ? <GameDetail key={route.id} id={route.id} />
              : route.page === "collections" ? <Collections selected={route.id} />
              : route.page === "platforms" ? <Platforms />
              : route.page === "activity" ? <Activity />
              : <Settings />}
          </div>
        </main>
      </div>
      )}
      <AddGameModal open={adding} onClose={() => setAdding(false)} />
      <Toast />
    </div>
  );
}
