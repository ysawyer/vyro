import { motion } from "framer-motion";
import { Activity, Heart, History, Home, Layers, Library, Monitor, PanelLeftClose, PanelLeftOpen, Settings, User, HardDriveDownload } from "lucide-react";
import type { ReactNode } from "react";
import { useApp } from "../stores/app";
import type { Route } from "../types";

function Item({ icon, label, active, onClick, collapsed }: { icon: ReactNode; label: string; active: boolean; onClick: () => void; collapsed: boolean }) {
  return (
    <button
      onClick={onClick}
      title={collapsed ? label : undefined}
      aria-current={active ? "page" : undefined}
      className={`flex h-9 w-full items-center gap-3 rounded-md px-3 text-left transition-colors ${active ? "bg-surface text-fg" : "text-muted hover:bg-surface/60 hover:text-fg"}`}
    >
      <span className={active ? "text-accent" : ""}>{icon}</span>
      {!collapsed && <span className="truncate">{label}</span>}
    </button>
  );
}

export function Sidebar({ version }: { version: string }) {
  const { route, navigate, sidebarCollapsed: collapsed, toggleSidebar } = useApp();
  const isLib = (f: string) => route.page === "library" && route.filter === f;
  const go = (r: Route) => () => navigate(r);

  return (
    <motion.nav
      animate={{ width: collapsed ? 56 : 224 }}
      transition={{ duration: 0.16 }}
      className="flex shrink-0 flex-col border-r border-line bg-bg2 p-2"
      aria-label="Main navigation"
    >
      <Item collapsed={collapsed} icon={<Home size={18} />} label="Home" active={route.page === "home"} onClick={go({ page: "home" })} />
      {!collapsed && <div className="mb-1 mt-4 px-3 text-xs text-muted">Library</div>}
      {collapsed && <div className="my-2 border-t border-line" />}
      <Item collapsed={collapsed} icon={<Library size={18} />} label="All games" active={isLib("all") || route.page === "game"} onClick={go({ page: "library", filter: "all" })} />
      <Item collapsed={collapsed} icon={<HardDriveDownload size={18} />} label="Installed" active={isLib("installed")} onClick={go({ page: "library", filter: "installed" })} />
      <Item collapsed={collapsed} icon={<Heart size={18} />} label="Favorites" active={isLib("favorites")} onClick={go({ page: "library", filter: "favorites" })} />
      <Item collapsed={collapsed} icon={<History size={18} />} label="Recently played" active={isLib("recent")} onClick={go({ page: "library", filter: "recent" })} />
      <div className="my-2 border-t border-line" />
      <Item collapsed={collapsed} icon={<Layers size={18} />} label="Collections" active={route.page === "collections"} onClick={go({ page: "collections" })} />
      <Item collapsed={collapsed} icon={<Monitor size={18} />} label="Platforms" active={route.page === "platforms"} onClick={go({ page: "platforms" })} />
      <Item collapsed={collapsed} icon={<Activity size={18} />} label="Activity" active={route.page === "activity"} onClick={go({ page: "activity" })} />

      <div className="mt-auto space-y-1">
        <Item collapsed={collapsed} icon={<Settings size={18} />} label="Settings" active={route.page === "settings"} onClick={go({ page: "settings" })} />
        <div className="flex items-center gap-3 px-3 py-2 text-xs text-muted">
          <User size={18} className="shrink-0" />
          {!collapsed && <span className="truncate">Local profile, v{version}</span>}
        </div>
        <button onClick={toggleSidebar} aria-label={collapsed ? "Expand sidebar" : "Collapse sidebar"} className="flex h-8 w-full items-center gap-3 rounded-md px-3 text-muted hover:text-fg">
          {collapsed ? <PanelLeftOpen size={18} /> : <><PanelLeftClose size={18} /><span className="text-xs">Collapse</span></>}
        </button>
      </div>
    </motion.nav>
  );
}

