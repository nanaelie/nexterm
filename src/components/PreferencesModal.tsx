import { useEffect, useRef, useState } from 'react';
import { X } from 'lucide-react';
import {
  AVAILABLE_FONTS,
  AVAILABLE_SHELLS,
  FONT_SIZE_RANGE,
  LINE_SPACING_RANGE,
  PADDING_RANGE,
  SCROLLBACK_RANGE,
  cloneConfig,
  colorsFromTheme,
  defaultConfig,
  exportConfigToml,
  importConfigToml,
  type AppConfig,
} from '../config';
import {
  SHORTCUT_DEFS,
  formatAccel,
  keyEventToAccel,
  normalizeShortcut,
  type ShortcutAction,
} from '../shortcuts';
import { availableThemes, isBuiltin, saveCustomTheme, type Theme } from '../themes';

export type PrefTab =
  | 'Appearance'
  | 'Typography'
  | 'Terminal'
  | 'Security'
  | 'Shortcuts'
  | 'Configuration';

const TABS: PrefTab[] = [
  'Appearance',
  'Typography',
  'Terminal',
  'Security',
  'Shortcuts',
  'Configuration',
];

interface PreferencesModalProps {
  initialTab: PrefTab;
  config: AppConfig;
  theme: Theme;
  onUpdateConfig: (next: AppConfig) => void;
  onRequestConfirm: (opts: {
    title: string;
    detail: string;
    verb: string;
    onConfirm: () => void;
  }) => void;
  onClose: () => void;
}

function SwitchControl({
  checked,
  onChange,
}: {
  checked: boolean;
  onChange: (next: boolean) => void;
}) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      className={`nt-switch ${checked ? 'checked' : ''}`}
      onClick={() => onChange(!checked)}
    >
      <span className="nt-switch-thumb" />
    </button>
  );
}

export function PreferencesModal({
  initialTab,
  config,
  theme,
  onUpdateConfig,
  onRequestConfirm,
  onClose,
}: PreferencesModalProps) {
  const [activeTab, setActiveTab] = useState<PrefTab>(initialTab);
  const [status, setStatus] = useState<{ kind: 'hint' | 'error'; text: string }>({
    kind: 'hint',
    text: '',
  });
  const [capturing, setCapturing] = useState<ShortcutAction | null>(null);
  const [dirError, setDirError] = useState(false);
  const fileInputRef = useRef<HTMLInputElement | null>(null);

  const { themes: themeList, errors: themeErrors } = availableThemes(config);

  useEffect(() => {
    if (activeTab === 'Appearance' && themeErrors.length > 0) {
      setStatus({ kind: 'error', text: themeErrors.join('\n') });
    }
  }, [activeTab, themeErrors]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (capturing) {
        e.preventDefault();
        e.stopPropagation();
        if (e.key === 'Escape') {
          setCapturing(null);
          return;
        }
        if (e.key === 'Backspace') {
          const next = cloneConfig(config);
          next.shortcuts[capturing] = '';
          onUpdateConfig(next);
          setStatus({ kind: 'hint', text: '' });
          setCapturing(null);
          return;
        }
        const accel = keyEventToAccel(e);
        if (!accel) return;
        const res = normalizeShortcut(accel);
        if (!res.ok) {
          setStatus({ kind: 'error', text: res.reason });
          setCapturing(null);
          return;
        }
        const dup = SHORTCUT_DEFS.find(
          (d) => d.field !== capturing && config.shortcuts[d.field] && normalizeShortcut(config.shortcuts[d.field]).ok &&
            (normalizeShortcut(config.shortcuts[d.field]) as { ok: true; key: string }).key === res.key,
        );
        if (dup) {
          setStatus({ kind: 'error', text: `Already used by "${dup.label}".` });
          setCapturing(null);
          return;
        }
        const next = cloneConfig(config);
        next.shortcuts[capturing] = accel;
        onUpdateConfig(next);
        setStatus({ kind: 'hint', text: '' });
        setCapturing(null);
        return;
      }

      if (e.key === 'Escape') {
        e.preventDefault();
        onClose();
      }
    };
    window.addEventListener('keydown', onKey, true);
    return () => window.removeEventListener('keydown', onKey, true);
  }, [capturing, config, onUpdateConfig, onClose]);

  const update = (mutator: (draft: AppConfig) => void) => {
    const next = cloneConfig(config);
    mutator(next);
    onUpdateConfig(next);
  };

  const handleExport = () => {
    try {
      const toml = exportConfigToml(config);
      const blob = new Blob([toml], { type: 'application/toml;charset=utf-8' });
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = 'nexterm-config.toml';
      a.click();
      URL.revokeObjectURL(url);
      setStatus({ kind: 'hint', text: 'Exported nexterm-config.toml' });
    } catch (err) {
      setStatus({ kind: 'error', text: `Export failed: ${String(err)}` });
    }
  };

  const handleImportFile = async (file: File) => {
    try {
      const text = await file.text();
      const result = importConfigToml(text, config.terminal.default_shell);
      if (!result.ok) {
        setStatus({
          kind: 'error',
          text: `Import refused, nothing was changed.\n${result.error}`,
        });
        return;
      }
      onUpdateConfig(result.config);
      setStatus({
        kind: 'hint',
        text: result.notes.length > 0 ? result.notes.join('\n') : 'Configuration imported.',
      });
    } catch (err) {
      setStatus({ kind: 'error', text: `Import failed: ${String(err)}` });
    }
  };

  const shells = AVAILABLE_SHELLS.includes(config.terminal.default_shell)
    ? AVAILABLE_SHELLS
    : [...AVAILABLE_SHELLS, config.terminal.default_shell];

  const fonts = AVAILABLE_FONTS.includes(config.typography.font_family)
    ? AVAILABLE_FONTS
    : [config.typography.font_family, ...AVAILABLE_FONTS];

  return (
    <div className="modal-backdrop" onMouseDown={onClose}>
      <div
        className="dialog-window"
        role="dialog"
        aria-modal="true"
        onMouseDown={(e) => e.stopPropagation()}
      >
        <div className="dialog-header">
          <div />
          <div className="header-title">Settings</div>
          <button
            type="button"
            className="flat window-close"
            title="Close settings"
            onClick={onClose}
          >
            <X size={15} />
          </button>
        </div>

        <div className="pref-tabs">
          {TABS.map((tab) => (
            <button
              key={tab}
              type="button"
              className={`pref-tab ${activeTab === tab ? 'active' : ''}`}
              onClick={() => {
                setCapturing(null);
                setStatus({ kind: 'hint', text: '' });
                setActiveTab(tab);
              }}
            >
              {tab}
            </button>
          ))}
        </div>

        <div className="pref-body">
          {activeTab === 'Appearance' && (
            <>
              <div className="section">Thème</div>
              <div className="theme-grid">
                {themeList.map((t) => {
                  const selected = config.theme === t.name;
                  return (
                    <button
                      key={t.name}
                      type="button"
                      className={`theme-card ${selected ? 'active' : ''}`}
                      onClick={() => {
                        update((draft) => {
                          draft.theme = t.name;
                          draft.custom_theme = isBuiltin(t.name) ? null : t;
                          draft.colors = colorsFromTheme(t);
                        });
                      }}
                    >
                      <div
                        className="theme-card-preview"
                        style={{
                          background: t.terminal_background,
                          borderColor: t.border,
                        }}
                      >
                        <span style={{ color: t.accent, fontWeight: 700 }}>$</span>
                        <span style={{ color: t.terminal_foreground }}>ls</span>
                        <span
                          className="theme-card-cursor"
                          style={{ background: t.cursor }}
                        />
                      </div>
                      <div className="theme-card-meta">
                        <span className="theme-card-name">{t.name}</span>
                        <div className="theme-card-swatches">
                          {[t.ansi[1], t.ansi[2], t.ansi[3], t.ansi[4], t.ansi[5]].map((c, idx) => (
                            <span
                              key={idx}
                              style={{ background: c, width: 7, height: 7, borderRadius: 2 }}
                            />
                          ))}
                        </div>
                      </div>
                    </button>
                  );
                })}
              </div>

              <div className="section">Palette ANSI (16 couleurs)</div>
              <div className="ansi-grid">
                {theme.ansi.map((c, idx) => (
                  <div
                    key={idx}
                    className="ansi-swatch"
                    title={`Color ${idx}: ${c}`}
                    style={{ background: c }}
                  >
                    <span className="ansi-index">{idx}</span>
                  </div>
                ))}
              </div>

              <div className="section">Terminal colors</div>
              {(
                [
                  ['Background', 'background'],
                  ['Text', 'foreground'],
                  ['Cursor', 'cursor'],
                  ['Selection', 'selection'],
                ] as const
              ).map(([label, field]) => (
                <div className="pref-row" key={field}>
                  <span className="pref-row-label">{label}</span>
                  <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
                    <span className="hint mono">{config.colors[field]}</span>
                    <input
                      type="color"
                      className="nt-color"
                      value={/^#[0-9a-fA-F]{6}$/.test(config.colors[field]) ? config.colors[field] : '#000000'}
                      onChange={(e) => {
                        const value = e.target.value;
                        update((draft) => {
                          draft.colors[field] = value;
                        });
                      }}
                    />
                  </div>
                </div>
              ))}

              <div className="pref-row" style={{ marginTop: 4 }}>
                <span className="pref-row-label">Current colors</span>
                <button
                  type="button"
                  className="nt-btn"
                  onClick={() => {
                    try {
                      const path = saveCustomTheme(theme);
                      setStatus({ kind: 'hint', text: `Theme saved to ${path}` });
                    } catch (err) {
                      setStatus({ kind: 'error', text: `Could not save the theme: ${String(err)}` });
                    }
                  }}
                >
                  Save as theme
                </button>
              </div>
              <div className="hint">
                A saved theme appears in the list the next time Settings opens.
              </div>
            </>
          )}

          {activeTab === 'Typography' && (
            <>
              <div className="section">Font</div>
              <div className="pref-row">
                <span className="pref-row-label">Font family</span>
                <select
                  className="nt-select"
                  value={config.typography.font_family}
                  onChange={(e) =>
                    update((draft) => {
                      draft.typography.font_family = e.target.value;
                    })
                  }
                >
                  {fonts.map((f) => (
                    <option key={f} value={f}>
                      {f}
                    </option>
                  ))}
                </select>
              </div>
              <div className="pref-row">
                <span className="pref-row-label">Font size</span>
                <input
                  type="number"
                  className="nt-input"
                  style={{ width: 90 }}
                  min={FONT_SIZE_RANGE[0]}
                  max={FONT_SIZE_RANGE[1]}
                  step={1}
                  value={config.typography.font_size}
                  onChange={(e) => {
                    const v = Math.min(
                      FONT_SIZE_RANGE[1],
                      Math.max(FONT_SIZE_RANGE[0], Number(e.target.value) || 10),
                    );
                    update((draft) => {
                      draft.typography.font_size = v;
                    });
                  }}
                />
              </div>
              <div className="pref-row">
                <span className="pref-row-label">Line spacing</span>
                <input
                  type="number"
                  className="nt-input"
                  style={{ width: 90 }}
                  min={LINE_SPACING_RANGE[0]}
                  max={LINE_SPACING_RANGE[1]}
                  step={0.05}
                  value={config.typography.line_spacing}
                  onChange={(e) => {
                    const v = Math.min(
                      LINE_SPACING_RANGE[1],
                      Math.max(LINE_SPACING_RANGE[0], Number(e.target.value) || 1.0),
                    );
                    update((draft) => {
                      draft.typography.line_spacing = Number(v.toFixed(2));
                    });
                  }}
                />
              </div>
            </>
          )}

          {activeTab === 'Terminal' && (
            <>
              <div className="section">New terminals</div>
              <div className="pref-row">
                <span className="pref-row-label">Shell</span>
                <select
                  className="nt-select"
                  value={config.terminal.default_shell}
                  onChange={(e) =>
                    update((draft) => {
                      draft.terminal.default_shell = e.target.value;
                    })
                  }
                >
                  {shells.map((s) => (
                    <option key={s} value={s}>
                      {s}
                    </option>
                  ))}
                </select>
              </div>
              <div className="pref-row">
                <span className="pref-row-label">Login shell</span>
                <SwitchControl
                  checked={config.terminal.login_shell}
                  onChange={(v) =>
                    update((draft) => {
                      draft.terminal.login_shell = v;
                    })
                  }
                />
              </div>
              <div className="pref-row">
                <span className="pref-row-label">Startup directory</span>
                <input
                  type="text"
                  className={`nt-input mono ${dirError ? 'error' : ''}`}
                  style={{ width: 220 }}
                  value={config.terminal.startup_directory}
                  onChange={(e) => {
                    const val = e.target.value;
                    if (!val.startsWith('/')) {
                      setDirError(true);
                      setStatus({
                        kind: 'error',
                        text: 'The startup directory must be an absolute path.',
                      });
                    } else {
                      setDirError(false);
                      setStatus({ kind: 'hint', text: '' });
                    }
                    update((draft) => {
                      draft.terminal.startup_directory = val;
                    });
                  }}
                />
              </div>
              <div className="pref-row">
                <span className="pref-row-label">New tab opens in</span>
                <select
                  className="nt-select"
                  value={config.behavior.new_terminal_directory}
                  onChange={(e) =>
                    update((draft) => {
                      draft.behavior.new_terminal_directory = e.target.value as
                        | 'current'
                        | 'configured';
                    })
                  }
                >
                  <option value="configured">Startup directory</option>
                  <option value="current">Current directory</option>
                </select>
              </div>
              <div className="hint">
                These four settings apply to terminals opened from now on.
              </div>

              <div className="section">Display</div>
              <div className="pref-row">
                <span className="pref-row-label">Scrollback lines</span>
                <input
                  type="number"
                  className="nt-input"
                  style={{ width: 110 }}
                  min={SCROLLBACK_RANGE[0]}
                  max={SCROLLBACK_RANGE[1]}
                  step={1000}
                  value={config.terminal.scrollback_limit}
                  onChange={(e) => {
                    const v = Math.min(
                      SCROLLBACK_RANGE[1],
                      Math.max(SCROLLBACK_RANGE[0], Number(e.target.value) || 0),
                    );
                    update((draft) => {
                      draft.terminal.scrollback_limit = v;
                    });
                  }}
                />
              </div>
              <div className="pref-row">
                <span className="pref-row-label">Padding (px)</span>
                <input
                  type="number"
                  className="nt-input"
                  style={{ width: 90 }}
                  min={PADDING_RANGE[0]}
                  max={PADDING_RANGE[1]}
                  step={1}
                  value={config.terminal.padding}
                  onChange={(e) => {
                    const v = Math.min(
                      PADDING_RANGE[1],
                      Math.max(PADDING_RANGE[0], Number(e.target.value) || 0),
                    );
                    update((draft) => {
                      draft.terminal.padding = v;
                    });
                  }}
                />
              </div>
              <div className="pref-row">
                <span className="pref-row-label">Cursor shape</span>
                <select
                  className="nt-select"
                  value={config.terminal.cursor_shape}
                  onChange={(e) =>
                    update((draft) => {
                      draft.terminal.cursor_shape = e.target.value as
                        | 'block'
                        | 'ibeam'
                        | 'underline';
                    })
                  }
                >
                  <option value="block">Block</option>
                  <option value="ibeam">I-beam</option>
                  <option value="underline">Underline</option>
                </select>
              </div>
              <div className="pref-row">
                <span className="pref-row-label">Blinking cursor</span>
                <SwitchControl
                  checked={config.terminal.cursor_blinking}
                  onChange={(v) =>
                    update((draft) => {
                      draft.terminal.cursor_blinking = v;
                    })
                  }
                />
              </div>
              <div className="pref-row">
                <span className="pref-row-label">Bold text in bright colors</span>
                <SwitchControl
                  checked={config.terminal.bold_is_bright}
                  onChange={(v) =>
                    update((draft) => {
                      draft.terminal.bold_is_bright = v;
                    })
                  }
                />
              </div>
              <div className="pref-row">
                <span className="pref-row-label">Scroll on new output</span>
                <SwitchControl
                  checked={config.terminal.scroll_on_output}
                  onChange={(v) =>
                    update((draft) => {
                      draft.terminal.scroll_on_output = v;
                    })
                  }
                />
              </div>
              <div className="pref-row">
                <span className="pref-row-label">Audible bell</span>
                <SwitchControl
                  checked={config.terminal.bell === 'audible'}
                  onChange={(v) =>
                    update((draft) => {
                      draft.terminal.bell = v ? 'audible' : 'none';
                    })
                  }
                />
              </div>

              <div className="section">Behavior</div>
              <div className="pref-row">
                <span className="pref-row-label">Copy on selection</span>
                <SwitchControl
                  checked={config.behavior.copy_on_selection}
                  onChange={(v) =>
                    update((draft) => {
                      draft.behavior.copy_on_selection = v;
                    })
                  }
                />
              </div>
              <div className="pref-row">
                <span className="pref-row-label">Confirm closing a running command</span>
                <SwitchControl
                  checked={config.behavior.confirm_close}
                  onChange={(v) =>
                    update((draft) => {
                      draft.behavior.confirm_close = v;
                    })
                  }
                />
              </div>
              <div className="pref-row">
                <span className="pref-row-label">Close tab when the shell exits</span>
                <SwitchControl
                  checked={config.behavior.close_on_exit}
                  onChange={(v) =>
                    update((draft) => {
                      draft.behavior.close_on_exit = v;
                    })
                  }
                />
              </div>
              <div className="pref-row">
                <span className="pref-row-label">After closing the last tab</span>
                <select
                  className="nt-select"
                  value={config.behavior.close_last_tab}
                  onChange={(e) =>
                    update((draft) => {
                      draft.behavior.close_last_tab = e.target.value as 'replace' | 'close';
                    })
                  }
                >
                  <option value="replace">Open a new one</option>
                  <option value="close">Close the window</option>
                </select>
              </div>
            </>
          )}

          {activeTab === 'Security' && (
            <>
              <div className="section">Awareness</div>
              <div className="pref-row">
                <span className="pref-row-label">Status bar (HUD)</span>
                <SwitchControl
                  checked={config.security.hud}
                  onChange={(v) =>
                    update((draft) => {
                      draft.security.hud = v;
                    })
                  }
                />
              </div>
              <div className="hint">
                Shows user, host, directory, running process, local IP and VPN state at the bottom.
              </div>
              <div className="pref-row">
                <span className="pref-row-label">Root and SSH alerts</span>
                <SwitchControl
                  checked={config.security.privilege_alerts}
                  onChange={(v) =>
                    update((draft) => {
                      draft.security.privilege_alerts = v;
                    })
                  }
                />
              </div>
              <div className="hint">
                Red for root, orange for SSH. Only local processes are seen: becoming root on a
                remote server is not detected.
              </div>

              <div className="section">Protection</div>
              <div className="pref-row">
                <span className="pref-row-label">Paste guard</span>
                <SwitchControl
                  checked={config.security.paste_guard}
                  onChange={(v) =>
                    update((draft) => {
                      draft.security.paste_guard = v;
                    })
                  }
                />
              </div>
              <div className="hint">
                Confirms multi-line or risky pastes. It catches accidents, not every dangerous
                command.
              </div>

              <div className="section">Tools</div>
              <div className="pref-row">
                <span className="pref-row-label">Local network panel</span>
                <SwitchControl
                  checked={config.security.network_panel}
                  onChange={(v) =>
                    update((draft) => {
                      draft.security.network_panel = v;
                    })
                  }
                />
              </div>
              <div className="hint">
                Interfaces and listening ports of this machine, without scanning.
              </div>
            </>
          )}

          {activeTab === 'Shortcuts' && (
            <>
              <div className="hint">
                Click a shortcut and press the new keys. Backspace disables it, Escape cancels.
              </div>
              {SHORTCUT_DEFS.map((def) => {
                const isCapturing = capturing === def.field;
                return (
                  <div className="pref-row" key={def.field}>
                    <span className="pref-row-label">{def.label}</span>
                    <button
                      type="button"
                      className={`nt-btn mono ${isCapturing ? 'active' : ''}`}
                      style={{ minWidth: 155 }}
                      onClick={() => setCapturing(isCapturing ? null : def.field)}
                    >
                      {isCapturing ? 'Press keys...' : formatAccel(config.shortcuts[def.field])}
                    </button>
                  </div>
                );
              })}
            </>
          )}

          {activeTab === 'Configuration' && (
            <>
              <div className="section">Configuration file</div>
              <div className="hint mono">~/.config/nexterm/config.toml (persisted locally)</div>
              <div className="pref-row">
                <span className="pref-row-label">Export every preference</span>
                <button type="button" className="nt-btn" onClick={handleExport}>
                  Export…
                </button>
              </div>
              <div className="pref-row">
                <span className="pref-row-label">Load preferences from a file</span>
                <button
                  type="button"
                  className="nt-btn"
                  onClick={() => fileInputRef.current?.click()}
                >
                  Import…
                </button>
                <input
                  ref={fileInputRef}
                  type="file"
                  accept=".toml"
                  style={{ display: 'none' }}
                  onChange={(e) => {
                    const file = e.target.files?.[0];
                    if (file) {
                      void handleImportFile(file);
                    }
                    e.target.value = '';
                  }}
                />
              </div>
              <div className="pref-row">
                <span className="pref-row-label">Return to the defaults</span>
                <button
                  type="button"
                  className="nt-btn"
                  onClick={() =>
                    onRequestConfirm({
                      title: 'Restore the default preferences?',
                      detail: 'Your colors, shortcuts and terminal settings will be replaced.',
                      verb: 'Restore',
                      onConfirm: () => {
                        onUpdateConfig(defaultConfig());
                        setStatus({ kind: 'hint', text: 'Default preferences restored.' });
                      },
                    })
                  }
                >
                  Restore defaults
                </button>
              </div>
            </>
          )}
        </div>

        {status.text && (
          <div className={`pref-status ${status.kind === 'error' ? 'error' : 'hint'}`}>
            {status.text}
          </div>
        )}
      </div>
    </div>
  );
}
