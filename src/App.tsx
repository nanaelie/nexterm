import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import {
  Command,
  Menu,
  PanelRight,
  Plus,
  Columns2,
  Rows2,
  Maximize2,
  Minimize2,
  X,
} from 'lucide-react';
import {
  FONT_SIZE_RANGE,
  cloneConfig,
  colorsFromTheme,
  defaultConfig,
  exportConfigToml,
  loadConfig,
  saveConfig,
  type AppConfig,
} from './config';
import { applyThemeCss, availableThemes, isBuiltin, resolveTheme } from './themes';
import { formatAccel, matchesShortcut } from './shortcuts';
import { analyzePaste, previewPaste } from './security/pasteGuard';
import {
  sessionAlertClass,
  sessionShortBadge,
  type SessionState,
} from './security/privilege';
import { getNetworkSnapshot } from './security/network';
import { TerminalPane, type TerminalHandle } from './terminal/TerminalPane';
import { HudBar } from './components/HudBar';
import { SearchBar } from './components/SearchBar';
import { ToolsDrawer, type DrawerTab } from './components/ToolsDrawer';
import { CommandPalette, type PaletteCommand } from './components/CommandPalette';
import { PreferencesModal, type PrefTab } from './components/PreferencesModal';
import { AboutModal } from './components/AboutModal';
import { ConfirmDialog } from './components/ConfirmDialog';
import { PWAInstallButton } from './components/PWAInstallButton';
import { OfflineIndicator } from './components/OfflineIndicator';

interface PaneRecord {
  id: number;
  title: string;
  cwd: string;
  startDirectory: string;
  session: SessionState;
  runningCommand: string | null;
  exited: boolean;
  hasSelection: boolean;
}

interface TabRecord {
  id: number;
  number: number;
  splitDirection: 'row' | 'column';
  panes: PaneRecord[];
  activePaneId: number;
}

interface DialogState {
  title: string;
  detail: string;
  preview?: string;
  verb?: string;
  destructive?: boolean;
  onConfirm?: () => void;
}

interface ContextMenuState {
  x: number;
  y: number;
}

function createPane(id: number, startDirectory: string): PaneRecord {
  return {
    id,
    title: 'analyst@nexterm-web: ~',
    cwd: startDirectory,
    startDirectory,
    session: { kind: 'local' },
    runningCommand: null,
    exited: false,
    hasSelection: false,
  };
}

export default function App() {
  const initialLoad = useMemo(() => loadConfig(), []);
  const [config, setConfig] = useState<AppConfig>(initialLoad.config);
  const [tabs, setTabs] = useState<TabRecord[]>(() => [
    {
      id: 1,
      number: 1,
      splitDirection: 'row',
      panes: [createPane(101, initialLoad.config.terminal.startup_directory)],
      activePaneId: 101,
    },
  ]);
  const [activeTabId, setActiveTabId] = useState<number>(1);
  const nextTabIdRef = useRef(2);
  const nextPaneIdRef = useRef(102);

  const [searchOpen, setSearchOpen] = useState(false);
  const [searchQuery, setSearchQuery] = useState('');
  const [searchCase, setSearchCase] = useState(false);
  const [searchStatus, setSearchStatus] = useState('');

  const [drawerOpen, setDrawerOpen] = useState(false);
  const [drawerTab, setDrawerTab] = useState<DrawerTab>('snippets');
  const [paletteOpen, setPaletteOpen] = useState(false);

  const [menuOpen, setMenuOpen] = useState(false);
  const [contextMenu, setContextMenu] = useState<ContextMenuState | null>(null);
  const [prefTab, setPrefTab] = useState<PrefTab | null>(null);
  const [aboutOpen, setAboutOpen] = useState(false);
  const [dialog, setDialog] = useState<DialogState | null>(() =>
    initialLoad.warnings.length > 0
      ? {
          title: 'Configuration warning',
          detail: initialLoad.warnings.join('\n\n'),
        }
      : null,
  );
  const [isFullscreen, setIsFullscreen] = useState(false);
  const [dragTabId, setDragTabId] = useState<number | null>(null);
  const [dragOverTabId, setDragOverTabId] = useState<number | null>(null);
  const [interfaces, setInterfaces] = useState(() => getNetworkSnapshot().interfaces);

  const termRefs = useRef<Map<number, TerminalHandle>>(new Map());
  const menuAnchorRef = useRef<HTMLButtonElement | null>(null);

  const theme = useMemo(() => resolveTheme(config), [config]);
  const activeTab = tabs.find((t) => t.id === activeTabId) ?? tabs[0];
  const activePane =
    activeTab?.panes.find((p) => p.id === activeTab.activePaneId) ?? activeTab?.panes[0];

  useEffect(() => {
    applyThemeCss(theme, config.terminal.padding);
  }, [theme, config.terminal.padding]);

  useEffect(() => {
    const sync = () => setInterfaces(getNetworkSnapshot().interfaces);
    window.addEventListener('online', sync);
    window.addEventListener('offline', sync);
    const timer = window.setInterval(sync, 5000);
    return () => {
      window.removeEventListener('online', sync);
      window.removeEventListener('offline', sync);
      window.clearInterval(timer);
    };
  }, []);

  useEffect(() => {
    const onFs = () => setIsFullscreen(Boolean(document.fullscreenElement));
    document.addEventListener('fullscreenchange', onFs);
    return () => document.removeEventListener('fullscreenchange', onFs);
  }, []);

  useEffect(() => {
    if (!menuOpen && !contextMenu) return;
    const onDown = () => {
      setMenuOpen(false);
      setContextMenu(null);
    };
    window.addEventListener('mousedown', onDown);
    return () => window.removeEventListener('mousedown', onDown);
  }, [menuOpen, contextMenu]);

  const updateConfig = useCallback((next: AppConfig) => {
    setConfig(next);
    saveConfig(next);
    if (!next.security.network_panel) {
      setDrawerTab((current) => (current === 'network' ? 'snippets' : current));
    }
  }, []);

  const zoom = useCallback(
    (step: number | null) => {
      const next = cloneConfig(config);
      const defaults = defaultConfig();
      const [min, max] = FONT_SIZE_RANGE;
      next.typography.font_size =
        step === null
          ? defaults.typography.font_size
          : Math.min(max, Math.max(min, next.typography.font_size + step));
      updateConfig(next);
    },
    [config, updateConfig],
  );

  const patchPane = useCallback(
    (tabId: number, paneId: number, patch: Partial<PaneRecord>) => {
      setTabs((prev) =>
        prev.map((tab) =>
          tab.id !== tabId
            ? tab
            : {
                ...tab,
                panes: tab.panes.map((p) => (p.id === paneId ? { ...p, ...patch } : p)),
              },
        ),
      );
    },
    [],
  );

  const addTab = useCallback(() => {
    let number = tabs.length + 1;
    while (tabs.some((t) => t.number === number)) number++;
    const tabId = nextTabIdRef.current++;
    const paneId = nextPaneIdRef.current++;
    const startDirectory =
      config.behavior.new_terminal_directory === 'current' && activePane
        ? activePane.cwd
        : config.terminal.startup_directory;

    const newTab: TabRecord = {
      id: tabId,
      number,
      splitDirection: 'row',
      panes: [createPane(paneId, startDirectory)],
      activePaneId: paneId,
    };
    setTabs((prev) => [...prev, newTab]);
    setActiveTabId(tabId);
  }, [tabs, config, activePane]);

  const splitActiveTab = useCallback(
    (direction: 'row' | 'column') => {
      if (!activeTab) return;
      if (activeTab.panes.length >= 4) return;
      const paneId = nextPaneIdRef.current++;
      const startDirectory =
        config.behavior.new_terminal_directory === 'current' && activePane
          ? activePane.cwd
          : config.terminal.startup_directory;
      const newPane = createPane(paneId, startDirectory);
      setTabs((prev) =>
        prev.map((t) =>
          t.id === activeTab.id
            ? {
                ...t,
                splitDirection: direction,
                panes: [...t.panes, newPane],
                activePaneId: paneId,
              }
            : t,
        ),
      );
    },
    [activeTab, activePane, config],
  );

  const removeTab = useCallback(
    (tabId: number) => {
      setTabs((prev) => {
        const idx = prev.findIndex((t) => t.id === tabId);
        if (idx === -1) return prev;
        prev[idx].panes.forEach((p) => {
          termRefs.current.get(p.id)?.dispose();
          termRefs.current.delete(p.id);
        });
        const nextTabs = prev.filter((t) => t.id !== tabId);
        if (nextTabs.length === 0) {
          const newTabId = nextTabIdRef.current++;
          const newPaneId = nextPaneIdRef.current++;
          setActiveTabId(newTabId);
          return [
            {
              id: newTabId,
              number: 1,
              splitDirection: 'row',
              panes: [createPane(newPaneId, config.terminal.startup_directory)],
              activePaneId: newPaneId,
            },
          ];
        }
        if (activeTabId === tabId) {
          setActiveTabId(nextTabs[Math.min(idx, nextTabs.length - 1)].id);
        }
        return nextTabs;
      });
    },
    [activeTabId, config.terminal.startup_directory],
  );

  const removePane = useCallback(
    (tabId: number, paneId: number) => {
      termRefs.current.get(paneId)?.dispose();
      termRefs.current.delete(paneId);
      setTabs((prev) =>
        prev.flatMap((tab) => {
          if (tab.id !== tabId) return [tab];
          const remaining = tab.panes.filter((p) => p.id !== paneId);
          if (remaining.length === 0) {
            return [];
          }
          const nextActive =
            tab.activePaneId === paneId ? remaining[remaining.length - 1].id : tab.activePaneId;
          return [{ ...tab, panes: remaining, activePaneId: nextActive }];
        }),
      );
    },
    [],
  );

  const requestCloseTab = useCallback(
    (tab: TabRecord) => {
      const running = tab.panes.find((p) => p.runningCommand);
      if (config.behavior.confirm_close && running) {
        setDialog({
          title: `Fermer Terminal ${tab.number} ?`,
          detail: `"${running.runningCommand}" est encore en cours d’exécution et sera arrêté.`,
          verb: 'Fermer l’onglet',
          destructive: true,
          onConfirm: () => removeTab(tab.id),
        });
        return;
      }
      removeTab(tab.id);
    },
    [config.behavior.confirm_close, removeTab],
  );

  const stepTab = useCallback(
    (delta: number) => {
      if (tabs.length < 2) return;
      const idx = tabs.findIndex((t) => t.id === activeTabId);
      if (idx === -1) return;
      setActiveTabId(tabs[(idx + delta + tabs.length) % tabs.length].id);
    },
    [tabs, activeTabId],
  );

  const copySelection = useCallback(() => {
    if (!activePane) return;
    const text = termRefs.current.get(activePane.id)?.getSelection();
    if (text && navigator.clipboard) {
      navigator.clipboard.writeText(text).catch(() => {});
    }
  }, [activePane]);

  const pasteChecked = useCallback(
    (text: string) => {
      if (!activePane || !text) return;
      const handle = termRefs.current.get(activePane.id);
      if (!handle) return;
      if (!config.security.paste_guard) {
        handle.pasteText(text);
        handle.focus();
        return;
      }
      const risks = analyzePaste(text);
      if (risks.length === 0) {
        handle.pasteText(text);
        handle.focus();
        return;
      }
      setDialog({
        title: 'Vérifiez ce collage',
        detail: `• ${risks.join('\n• ')}`,
        preview: previewPaste(text),
        verb: 'Coller quand même',
        destructive: true,
        onConfirm: () => {
          handle.pasteText(text);
          handle.focus();
        },
      });
    },
    [activePane, config.security.paste_guard],
  );

  const pasteFromClipboard = useCallback(async () => {
    if (!navigator.clipboard?.readText) return;
    try {
      const text = await navigator.clipboard.readText();
      if (text) pasteChecked(text);
    } catch {
      // Ignore declined clipboard permission.
    }
  }, [pasteChecked]);

  const runInActivePane = useCallback(
    (command: string) => {
      if (!activePane) return;
      const handle = termRefs.current.get(activePane.id);
      handle?.runCommand(command);
      handle?.focus();
    },
    [activePane],
  );

  const toggleFullscreen = useCallback(() => {
    if (document.fullscreenElement) {
      document.exitFullscreen().catch(() => {});
    } else {
      document.documentElement.requestFullscreen?.().catch(() => {});
    }
  }, []);

  const openDrawer = useCallback(
    (tab: DrawerTab) => {
      if (tab === 'network' && !config.security.network_panel) return;
      setDrawerOpen((open) => {
        if (open && drawerTab === tab) {
          if (activePane) termRefs.current.get(activePane.id)?.focus();
          return false;
        }
        setDrawerTab(tab);
        return true;
      });
    },
    [config.security.network_panel, drawerTab, activePane],
  );

  const selectAll = useCallback(() => {
    if (activePane) termRefs.current.get(activePane.id)?.selectAll();
  }, [activePane]);

  const clearTerminal = useCallback(() => {
    if (!activePane) return;
    const handle = termRefs.current.get(activePane.id);
    if (handle && !handle.isExited() && !handle.isRunningCommand()) {
      handle.clear();
      handle.focus();
    }
  }, [activePane]);

  const runSearch = useCallback(
    (query: string, caseSensitive: boolean, direction: 'next' | 'prev') => {
      if (!activePane) return;
      const handle = termRefs.current.get(activePane.id);
      if (!handle) return;
      if (!query) {
        handle.clearSearch();
        setSearchStatus('');
        return;
      }
      const found =
        direction === 'next'
          ? handle.findNext(query, caseSensitive)
          : handle.findPrevious(query, caseSensitive);
      setSearchStatus(found ? '' : 'Aucun résultat');
    },
    [activePane],
  );

  const closeSearch = useCallback(() => {
    setSearchOpen(false);
    setSearchStatus('');
    if (activePane) {
      const handle = termRefs.current.get(activePane.id);
      handle?.clearSearch();
      handle?.focus();
    }
  }, [activePane]);

  useEffect(() => {
    if (searchOpen) {
      runSearch(searchQuery, searchCase, 'prev');
    }
  }, [searchOpen, searchQuery, searchCase, activePane?.id, runSearch]);

  const paletteCommands: PaletteCommand[] = useMemo(() => {
    const { themes: themeList } = availableThemes(config);
    return [
      { id: 'new-tab', group: 'Terminal', label: 'Nouvel onglet', shortcut: formatAccel(config.shortcuts.new_tab), run: addTab },
      { id: 'split-row', group: 'Terminal', label: 'Scinder à droite', shortcut: 'Ctrl+Shift+D', run: () => splitActiveTab('row') },
      { id: 'split-col', group: 'Terminal', label: 'Scinder en bas', shortcut: 'Ctrl+Shift+E', run: () => splitActiveTab('column') },
      { id: 'search', group: 'Terminal', label: 'Rechercher dans l’historique', shortcut: formatAccel(config.shortcuts.search), run: () => setSearchOpen(true) },
      { id: 'clear', group: 'Terminal', label: 'Effacer l’écran', run: clearTerminal },
      { id: 'snippets', group: 'Outils', label: 'Ouvrir les Snippets', shortcut: 'Ctrl+Shift+B', run: () => openDrawer('snippets') },
      { id: 'ssh', group: 'Outils', label: 'Ouvrir les profils SSH', run: () => openDrawer('ssh') },
      { id: 'net', group: 'Sécurité', label: 'Panneau réseau local', shortcut: formatAccel(config.shortcuts.network_panel), run: () => openDrawer('network') },
      { id: 'settings', group: 'App', label: 'Paramètres', shortcut: formatAccel(config.shortcuts.settings), run: () => setPrefTab('Appearance') },
      { id: 'shortcuts', group: 'App', label: 'Raccourcis clavier', run: () => setPrefTab('Shortcuts') },
      { id: 'fullscreen', group: 'App', label: 'Plein écran', shortcut: formatAccel(config.shortcuts.fullscreen), run: toggleFullscreen },
      {
        id: 'export',
        group: 'Config',
        label: 'Exporter la configuration (TOML)',
        run: () => {
          const blob = new Blob([exportConfigToml(config)], { type: 'application/toml' });
          const url = URL.createObjectURL(blob);
          const a = document.createElement('a');
          a.href = url;
          a.download = 'nexterm-config.toml';
          a.click();
          URL.revokeObjectURL(url);
        },
      },
      { id: 'about', group: 'App', label: 'À propos de Nexterm', run: () => setAboutOpen(true) },
      ...themeList.map((t) => ({
        id: `theme-${t.name}`,
        group: 'Thème',
        label: `Appliquer ${t.name}`,
        run: () => {
          const next = cloneConfig(config);
          next.theme = t.name;
          next.custom_theme = isBuiltin(t.name) ? null : t;
          next.colors = colorsFromTheme(t);
          updateConfig(next);
        },
      })),
    ];
  }, [config, addTab, splitActiveTab, clearTerminal, openDrawer, toggleFullscreen, updateConfig]);

  // Global keyboard shortcuts
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (prefTab || aboutOpen || dialog) return;
      const isMod = e.ctrlKey || e.metaKey;

      if (isMod && e.shiftKey && e.key.toLowerCase() === 'p') {
        e.preventDefault();
        setPaletteOpen((open) => !open);
        return;
      }
      if (paletteOpen) return;

      if (isMod && e.shiftKey && e.key.toLowerCase() === 'd') {
        e.preventDefault();
        splitActiveTab('row');
        return;
      }
      if (isMod && e.shiftKey && e.key.toLowerCase() === 'e') {
        e.preventDefault();
        splitActiveTab('column');
        return;
      }
      if (isMod && e.shiftKey && e.key.toLowerCase() === 'b') {
        e.preventDefault();
        openDrawer('snippets');
        return;
      }

      const sc = config.shortcuts;
      if (matchesShortcut(e, sc.new_tab)) {
        e.preventDefault();
        addTab();
      } else if (matchesShortcut(e, sc.close_tab)) {
        e.preventDefault();
        if (activeTab) requestCloseTab(activeTab);
      } else if (matchesShortcut(e, sc.previous_tab)) {
        e.preventDefault();
        stepTab(-1);
      } else if (matchesShortcut(e, sc.next_tab)) {
        e.preventDefault();
        stepTab(1);
      } else if (matchesShortcut(e, sc.copy)) {
        e.preventDefault();
        copySelection();
      } else if (matchesShortcut(e, sc.paste) || (e.shiftKey && e.key === 'Insert')) {
        e.preventDefault();
        void pasteFromClipboard();
      } else if (matchesShortcut(e, sc.search)) {
        e.preventDefault();
        setSearchOpen(true);
      } else if (matchesShortcut(e, sc.network_panel)) {
        e.preventDefault();
        openDrawer('network');
      } else if (matchesShortcut(e, sc.settings)) {
        e.preventDefault();
        setPrefTab('Appearance');
      } else if (matchesShortcut(e, sc.fullscreen)) {
        e.preventDefault();
        toggleFullscreen();
      } else if (matchesShortcut(e, sc.font_increase)) {
        e.preventDefault();
        zoom(1);
      } else if (matchesShortcut(e, sc.font_decrease)) {
        e.preventDefault();
        zoom(-1);
      } else if (matchesShortcut(e, sc.font_reset)) {
        e.preventDefault();
        zoom(null);
      }
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [
    prefTab,
    aboutOpen,
    dialog,
    paletteOpen,
    config.shortcuts,
    addTab,
    splitActiveTab,
    activeTab,
    requestCloseTab,
    stepTab,
    copySelection,
    pasteFromClipboard,
    openDrawer,
    toggleFullscreen,
    zoom,
  ]);

  // Intercept browser paste events for Paste Guard
  useEffect(() => {
    const onPaste = (e: ClipboardEvent) => {
      if (prefTab || aboutOpen || dialog || searchOpen || paletteOpen) return;
      const text = e.clipboardData?.getData('text/plain');
      if (!text) return;
      if (config.security.paste_guard && analyzePaste(text).length > 0) {
        e.preventDefault();
        e.stopPropagation();
        pasteChecked(text);
      }
    };
    window.addEventListener('paste', onPaste, true);
    return () => window.removeEventListener('paste', onPaste, true);
  }, [prefTab, aboutOpen, dialog, searchOpen, paletteOpen, config.security.paste_guard, pasteChecked]);

  const rootAlertClass =
    config.security.privilege_alerts && activePane
      ? sessionAlertClass(activePane.session)
      : '';

  const menuRect = menuAnchorRef.current?.getBoundingClientRect();

  const handleReorderDrop = (targetId: number) => {
    if (dragTabId === null || dragTabId === targetId) {
      setDragTabId(null);
      setDragOverTabId(null);
      return;
    }
    setTabs((prev) => {
      const from = prev.findIndex((t) => t.id === dragTabId);
      const to = prev.findIndex((t) => t.id === targetId);
      if (from === -1 || to === -1) return prev;
      const copy = [...prev];
      const [moved] = copy.splice(from, 1);
      copy.splice(to, 0, moved);
      return copy;
    });
    setDragTabId(null);
    setDragOverTabId(null);
  };

  return (
    <div className={`main-root ${rootAlertClass}`}>
      {/* Single-row balanced header */}
      <header className="app-header">
        <div style={{ display: 'flex', alignItems: 'center', gap: 4 }}>
          <PWAInstallButton label="Installer" />
        </div>
        <div className="app-header-center">
          <span className="brand">Nexterm</span>
        </div>
        <div className="header-controls">
          <button
            type="button"
            className="flat"
            title="Palette de commandes (Ctrl+Shift+P)"
            onClick={() => setPaletteOpen(true)}
          >
            <Command size={15} />
          </button>
          <button
            type="button"
            className="flat"
            title="Scinder à droite (Ctrl+Shift+D)"
            onClick={() => splitActiveTab('row')}
          >
            <Columns2 size={15} />
          </button>
          <button
            type="button"
            className="flat"
            title="Scinder en bas (Ctrl+Shift+E)"
            onClick={() => splitActiveTab('column')}
          >
            <Rows2 size={15} />
          </button>
          <button
            type="button"
            className={`flat ${drawerOpen ? 'active' : ''}`}
            title="Outils (Snippets / SSH / Réseau) — Ctrl+Shift+B"
            onClick={() => openDrawer(drawerOpen ? drawerTab : 'snippets')}
          >
            <PanelRight size={15} />
          </button>
          <button
            type="button"
            className="flat"
            title="Nouveau terminal (Ctrl+Shift+T)"
            onClick={addTab}
          >
            <Plus size={16} />
          </button>
          <button
            ref={menuAnchorRef}
            type="button"
            className={`flat ${menuOpen ? 'active' : ''}`}
            title="Menu"
            onClick={() => {
              setContextMenu(null);
              setMenuOpen((o) => !o);
            }}
          >
            <Menu size={16} />
          </button>
          <button
            type="button"
            className="flat"
            title={isFullscreen ? 'Quitter plein écran' : 'Plein écran (F11)'}
            onClick={toggleFullscreen}
          >
            {isFullscreen ? <Minimize2 size={14} /> : <Maximize2 size={14} />}
          </button>
        </div>
      </header>

      {/* Tabs row (shown when >1 tab) */}
      {tabs.length > 1 && (
        <div className="tab-bar" role="tablist">
          {tabs.map((tab) => {
            const isActive = tab.id === activeTabId;
            const currentPane =
              tab.panes.find((p) => p.id === tab.activePaneId) ?? tab.panes[0];
            const badge =
              config.security.privilege_alerts && currentPane
                ? sessionShortBadge(currentPane.session)
                : null;
            const alertClass = currentPane ? sessionAlertClass(currentPane.session) : '';
            const label = currentPane?.exited
              ? `Terminal ${tab.number} · terminé`
              : currentPane?.title || `Terminal ${tab.number}`;
            return (
              <div
                key={tab.id}
                role="tab"
                aria-selected={isActive}
                draggable
                onDragStart={() => setDragTabId(tab.id)}
                onDragOver={(e) => {
                  e.preventDefault();
                  if (dragOverTabId !== tab.id) setDragOverTabId(tab.id);
                }}
                onDragLeave={() => setDragOverTabId(null)}
                onDrop={() => handleReorderDrop(tab.id)}
                onDragEnd={() => {
                  setDragTabId(null);
                  setDragOverTabId(null);
                }}
                className={`tab-item ${isActive ? 'active' : ''} ${
                  dragTabId === tab.id ? 'dragging' : ''
                } ${dragOverTabId === tab.id ? 'drag-over' : ''}`}
                onClick={() => setActiveTabId(tab.id)}
              >
                {badge && <span className={`badge ${alertClass}`}>{badge}</span>}
                <span
                  className={`tab-title ${currentPane?.exited ? 'tab-exited' : ''}`}
                  title={label}
                >
                  {label}
                </span>
                <button
                  type="button"
                  className="tab-close"
                  title="Fermer l’onglet"
                  onClick={(e) => {
                    e.stopPropagation();
                    requestCloseTab(tab);
                  }}
                >
                  <X size={13} />
                </button>
              </div>
            );
          })}
        </div>
      )}

      {/* Main terminal split stack + optional ToolsDrawer */}
      <div
        className="middle-area"
        onContextMenu={(e) => {
          e.preventDefault();
          setMenuOpen(false);
          setContextMenu({
            x: Math.min(e.clientX, window.innerWidth - 220),
            y: Math.min(e.clientY, window.innerHeight - 260),
          });
        }}
      >
        <div className="terminal-stack">
          {tabs.map((tab) => {
            const isTabActive = tab.id === activeTabId;
            return (
              <div
                key={tab.id}
                className={`terminal-page dir-${tab.splitDirection} ${
                  isTabActive ? '' : 'hidden'
                }`}
              >
                {tab.panes.map((pane) => (
                  <TerminalPane
                    key={pane.id}
                    ref={(handle) => {
                      if (handle) termRefs.current.set(pane.id, handle);
                      else termRefs.current.delete(pane.id);
                    }}
                    active={isTabActive && pane.id === tab.activePaneId}
                    focused={isTabActive && pane.id === tab.activePaneId}
                    showPaneClose={tab.panes.length > 1}
                    onFocus={() =>
                      setTabs((prev) =>
                        prev.map((t) =>
                          t.id === tab.id ? { ...t, activePaneId: pane.id } : t,
                        ),
                      )
                    }
                    onClosePane={() => removePane(tab.id, pane.id)}
                    config={config}
                    theme={theme}
                    startDirectory={pane.startDirectory}
                    onCwdChange={(cwd) => patchPane(tab.id, pane.id, { cwd })}
                    onTitleChange={(title) => {
                      if (!pane.exited) patchPane(tab.id, pane.id, { title });
                    }}
                    onSessionChange={(session) => patchPane(tab.id, pane.id, { session })}
                    onRunningChange={(runningCommand) =>
                      patchPane(tab.id, pane.id, { runningCommand })
                    }
                    onSelectionChange={(hasSelection) =>
                      patchPane(tab.id, pane.id, { hasSelection })
                    }
                    onExit={() => {
                      patchPane(tab.id, pane.id, {
                        exited: true,
                        title: `Terminal ${tab.number} · terminé`,
                      });
                      if (config.behavior.close_on_exit) {
                        removePane(tab.id, pane.id);
                      }
                    }}
                  />
                ))}
              </div>
            );
          })}
        </div>

        {drawerOpen && (
          <ToolsDrawer
            activeTab={drawerTab}
            onTabChange={(t) => {
              if (t === 'network' && !config.security.network_panel) return;
              setDrawerTab(t);
            }}
            onRunCommand={runInActivePane}
            onClose={() => {
              setDrawerOpen(false);
              if (activePane) termRefs.current.get(activePane.id)?.focus();
            }}
          />
        )}
      </div>

      {/* Scrollback Search Bar */}
      {searchOpen && (
        <SearchBar
          query={searchQuery}
          caseSensitive={searchCase}
          status={searchStatus}
          onQueryChange={setSearchQuery}
          onCaseToggle={() => setSearchCase((c) => !c)}
          onNext={() => runSearch(searchQuery, searchCase, 'next')}
          onPrevious={() => runSearch(searchQuery, searchCase, 'prev')}
          onClose={closeSearch}
        />
      )}

      {/* Security HUD Status Bar */}
      {config.security.hud && activePane && (
        <HudBar
          session={config.security.privilege_alerts ? activePane.session : { kind: 'local' }}
          cwd={activePane.cwd}
          processName={activePane.runningCommand}
          interfaces={interfaces}
          networkEnabled={config.security.network_panel}
          onToggleNetwork={() => openDrawer('network')}
        />
      )}

      {/* Main Hamburger Menu */}
      {menuOpen && menuRect && (
        <div
          className="popover-menu"
          style={{
            top: menuRect.bottom + 4,
            right: Math.max(8, window.innerWidth - menuRect.right),
          }}
          onMouseDown={(e) => e.stopPropagation()}
        >
          <div className="popover-section">
            <button type="button" className="popover-item" onClick={() => { setMenuOpen(false); addTab(); }}>
              <span>Nouvel onglet</span>
              <span className="popover-accel">{formatAccel(config.shortcuts.new_tab)}</span>
            </button>
            <button type="button" className="popover-item" onClick={() => { setMenuOpen(false); splitActiveTab('row'); }}>
              <span>Scinder à droite</span>
              <span className="popover-accel">Ctrl+Shift+D</span>
            </button>
            <button type="button" className="popover-item" onClick={() => { setMenuOpen(false); splitActiveTab('column'); }}>
              <span>Scinder en bas</span>
              <span className="popover-accel">Ctrl+Shift+E</span>
            </button>
          </div>
          <div className="popover-separator" />
          <div className="popover-section">
            <button type="button" className="popover-item" onClick={() => { setMenuOpen(false); setPaletteOpen(true); }}>
              <span>Palette de commandes...</span>
              <span className="popover-accel">Ctrl+Shift+P</span>
            </button>
            <button type="button" className="popover-item" onClick={() => { setMenuOpen(false); setSearchOpen(true); }}>
              <span>Rechercher...</span>
              <span className="popover-accel">{formatAccel(config.shortcuts.search)}</span>
            </button>
            <button type="button" className="popover-item" onClick={() => { setMenuOpen(false); openDrawer('snippets'); }}>
              <span>Snippets &amp; SSH</span>
              <span className="popover-accel">Ctrl+Shift+B</span>
            </button>
            <button
              type="button"
              className="popover-item"
              disabled={!config.security.network_panel}
              onClick={() => { setMenuOpen(false); openDrawer('network'); }}
            >
              <span>Panneau réseau</span>
              <span className="popover-accel">{formatAccel(config.shortcuts.network_panel)}</span>
            </button>
          </div>
          <div className="popover-separator" />
          <div className="popover-section">
            <button type="button" className="popover-item" onClick={() => { setMenuOpen(false); setPrefTab('Appearance'); }}>
              <span>Paramètres</span>
              <span className="popover-accel">{formatAccel(config.shortcuts.settings)}</span>
            </button>
            <button type="button" className="popover-item" onClick={() => { setMenuOpen(false); setPrefTab('Shortcuts'); }}>
              <span>Raccourcis</span>
            </button>
            <button type="button" className="popover-item" onClick={() => { setMenuOpen(false); setAboutOpen(true); }}>
              <span>À propos de Nexterm</span>
            </button>
          </div>
        </div>
      )}

      {/* Terminal Right-click Context Menu */}
      {contextMenu && activeTab && activePane && (
        <div
          className="popover-menu"
          style={{ left: contextMenu.x, top: contextMenu.y }}
          onMouseDown={(e) => e.stopPropagation()}
        >
          <div className="popover-section">
            <button
              type="button"
              className="popover-item"
              disabled={!activePane.hasSelection}
              onClick={() => { setContextMenu(null); copySelection(); }}
            >
              <span>Copier</span>
              <span className="popover-accel">{formatAccel(config.shortcuts.copy)}</span>
            </button>
            <button
              type="button"
              className="popover-item"
              onClick={() => { setContextMenu(null); void pasteFromClipboard(); }}
            >
              <span>Coller</span>
              <span className="popover-accel">{formatAccel(config.shortcuts.paste)}</span>
            </button>
            <button
              type="button"
              className="popover-item"
              onClick={() => { setContextMenu(null); selectAll(); }}
            >
              <span>Tout sélectionner</span>
            </button>
          </div>
          <div className="popover-separator" />
          <div className="popover-section">
            <button type="button" className="popover-item" onClick={() => { setContextMenu(null); splitActiveTab('row'); }}>
              <span>Scinder à droite</span>
              <span className="popover-accel">Ctrl+Shift+D</span>
            </button>
            <button type="button" className="popover-item" onClick={() => { setContextMenu(null); setSearchOpen(true); }}>
              <span>Rechercher...</span>
              <span className="popover-accel">{formatAccel(config.shortcuts.search)}</span>
            </button>
            <button
              type="button"
              className="popover-item"
              disabled={activePane.exited || activePane.runningCommand !== null}
              onClick={() => { setContextMenu(null); clearTerminal(); }}
            >
              <span>Effacer l’écran</span>
            </button>
          </div>
          <div className="popover-separator" />
          <div className="popover-section">
            <button type="button" className="popover-item" onClick={() => { setContextMenu(null); addTab(); }}>
              <span>Nouvel onglet</span>
              <span className="popover-accel">{formatAccel(config.shortcuts.new_tab)}</span>
            </button>
            <button type="button" className="popover-item" onClick={() => { setContextMenu(null); requestCloseTab(activeTab); }}>
              <span>Fermer l’onglet</span>
              <span className="popover-accel">{formatAccel(config.shortcuts.close_tab)}</span>
            </button>
          </div>
        </div>
      )}

      {/* Command Palette */}
      {paletteOpen && (
        <CommandPalette
          commands={paletteCommands}
          onClose={() => {
            setPaletteOpen(false);
            if (activePane) termRefs.current.get(activePane.id)?.focus();
          }}
        />
      )}

      {/* Preferences Modal */}
      {prefTab && (
        <PreferencesModal
          initialTab={prefTab}
          config={config}
          theme={theme}
          onUpdateConfig={updateConfig}
          onRequestConfirm={(opts) =>
            setDialog({
              title: opts.title,
              detail: opts.detail,
              verb: opts.verb,
              destructive: true,
              onConfirm: opts.onConfirm,
            })
          }
          onClose={() => {
            setPrefTab(null);
            if (activePane) termRefs.current.get(activePane.id)?.focus();
          }}
        />
      )}

      {/* About Modal */}
      {aboutOpen && (
        <AboutModal
          onClose={() => {
            setAboutOpen(false);
            if (activePane) termRefs.current.get(activePane.id)?.focus();
          }}
        />
      )}

      {/* Confirm / Paste Guard / Notify Dialog */}
      {dialog && (
        <ConfirmDialog
          title={dialog.title}
          detail={dialog.detail}
          preview={dialog.preview}
          verb={dialog.verb}
          destructive={dialog.destructive}
          onConfirm={dialog.onConfirm}
          onClose={() => setDialog(null)}
        />
      )}

      {/* Offline PWA indicator */}
      <OfflineIndicator />
    </div>
  );
}
