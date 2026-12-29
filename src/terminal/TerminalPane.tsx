import { useEffect, useImperativeHandle, useRef, forwardRef } from 'react';
import { Terminal } from '@xterm/xterm';
import { FitAddon } from '@xterm/addon-fit';
import { SearchAddon } from '@xterm/addon-search';
import type { AppConfig } from '../config';
import type { Theme } from '../themes';
import type { SessionState } from '../security/privilege';
import { SandboxShell } from './shell';

export interface TerminalHandle {
  focus: () => void;
  getSelection: () => string;
  hasSelection: () => boolean;
  selectAll: () => void;
  clear: () => void;
  pasteText: (text: string) => void;
  runCommand: (cmd: string) => void;
  findNext: (term: string, caseSensitive: boolean) => boolean;
  findPrevious: (term: string, caseSensitive: boolean) => boolean;
  clearSearch: () => void;
  isRunningCommand: () => boolean;
  isExited: () => boolean;
  getCwd: () => string;
  dispose: () => void;
}

interface TerminalPaneProps {
  active: boolean;
  config: AppConfig;
  theme: Theme;
  startDirectory: string;
  onCwdChange: (cwd: string) => void;
  onTitleChange: (title: string) => void;
  onSessionChange: (session: SessionState) => void;
  onRunningChange: (command: string | null) => void;
  onSelectionChange: (hasSelection: boolean) => void;
  onExit: (code: number) => void;
  focused?: boolean;
  showPaneClose?: boolean;
  onFocus?: () => void;
  onClosePane?: () => void;
}

function buildXtermTheme(theme: Theme) {
  return {
    background: '#00000000',
    foreground: theme.terminal_foreground,
    cursor: theme.cursor,
    cursorAccent: theme.terminal_background,
    selectionBackground: theme.selection,
    black: theme.ansi[0],
    red: theme.ansi[1],
    green: theme.ansi[2],
    yellow: theme.ansi[3],
    blue: theme.ansi[4],
    magenta: theme.ansi[5],
    cyan: theme.ansi[6],
    white: theme.ansi[7],
    brightBlack: theme.ansi[8],
    brightRed: theme.ansi[9],
    brightGreen: theme.ansi[10],
    brightYellow: theme.ansi[11],
    brightBlue: theme.ansi[12],
    brightMagenta: theme.ansi[13],
    brightCyan: theme.ansi[14],
    brightWhite: theme.ansi[15],
  };
}

function mapCursorShape(shape: AppConfig['terminal']['cursor_shape']): 'block' | 'bar' | 'underline' {
  if (shape === 'ibeam') return 'bar';
  if (shape === 'underline') return 'underline';
  return 'block';
}

export const TerminalPane = forwardRef<TerminalHandle, TerminalPaneProps>(function TerminalPane(
  {
    active,
    config,
    theme,
    startDirectory,
    onCwdChange,
    onTitleChange,
    onSessionChange,
    onRunningChange,
    onSelectionChange,
    onExit,
    focused = true,
    showPaneClose = false,
    onFocus,
    onClosePane,
  },
  ref,
) {
  const hostRef = useRef<HTMLDivElement | null>(null);
  const termRef = useRef<Terminal | null>(null);
  const fitRef = useRef<FitAddon | null>(null);
  const searchRef = useRef<SearchAddon | null>(null);
  const shellRef = useRef<SandboxShell | null>(null);
  const configRef = useRef(config);
  configRef.current = config;

  const callbacksRef = useRef({
    onCwdChange,
    onTitleChange,
    onSessionChange,
    onRunningChange,
    onSelectionChange,
    onExit,
  });
  callbacksRef.current = {
    onCwdChange,
    onTitleChange,
    onSessionChange,
    onRunningChange,
    onSelectionChange,
    onExit,
  };

  useEffect(() => {
    const host = hostRef.current;
    if (!host) return;

    const term = new Terminal({
      allowTransparency: true,
      cursorBlink: config.terminal.cursor_blinking,
      cursorStyle: mapCursorShape(config.terminal.cursor_shape),
      fontFamily: `"${config.typography.font_family}", "JetBrains Mono", "Fira Code", monospace`,
      fontSize: config.typography.font_size,
      lineHeight: config.typography.line_spacing,
      scrollback: config.terminal.scrollback_limit,
      theme: buildXtermTheme(theme),
      convertEol: true,
    });

    const fit = new FitAddon();
    const search = new SearchAddon();
    term.loadAddon(fit);
    term.loadAddon(search);
    term.open(host);

    const safeFit = () => {
      try {
        fit.fit();
      } catch {
        // Ignore zero-size fit during mount transitions.
      }
    };
    requestAnimationFrame(safeFit);

    const shell = new SandboxShell(config.terminal.default_shell, startDirectory, {
      write: (data) => {
        term.write(data);
        if (configRef.current.terminal.scroll_on_output) {
          term.scrollToBottom();
        }
      },
      clear: () => term.clear(),
      onCwdChange: (cwd) => callbacksRef.current.onCwdChange(cwd),
      onTitleChange: (title) => callbacksRef.current.onTitleChange(title),
      onSessionChange: (session) => callbacksRef.current.onSessionChange(session),
      onRunningChange: (cmd) => callbacksRef.current.onRunningChange(cmd),
      onExit: (code) => {
        term.write(`\r\n\x1b[33m[nexterm] Shell exited with status ${code}. Close the tab when done.\x1b[0m\r\n`);
        callbacksRef.current.onExit(code);
      },
    });

    term.onData((data) => {
      shell.handleInput(data);
    });

    term.onSelectionChange(() => {
      const has = term.hasSelection();
      callbacksRef.current.onSelectionChange(has);
      if (has && configRef.current.behavior.copy_on_selection) {
        const text = term.getSelection();
        if (text && navigator.clipboard) {
          navigator.clipboard.writeText(text).catch(() => {});
        }
      }
    });

    // Let global Nexterm shortcuts bubble up to the window handler instead of being swallowed by xterm.
    term.attachCustomKeyEventHandler((ev) => {
      if (ev.type !== 'keydown') return true;
      const isMod = ev.ctrlKey || ev.metaKey;
      if (
        isMod &&
        ev.shiftKey &&
        ['T', 'W', 'C', 'V', 'F', 'N', 'P', 'D', 'E', 'B'].includes(ev.key.toUpperCase())
      ) {
        return false;
      }
      if (isMod && (ev.key === 'PageUp' || ev.key === 'PageDown' || ev.key === ',' || ev.key === '+' || ev.key === '=' || ev.key === '-' || ev.key === '0')) {
        return false;
      }
      if (ev.key === 'F11') return false;
      if (ev.shiftKey && ev.key === 'Insert') return false;
      return true;
    });

    const resizeObserver = new ResizeObserver(safeFit);
    resizeObserver.observe(host);

    termRef.current = term;
    fitRef.current = fit;
    searchRef.current = search;
    shellRef.current = shell;

    shell.start();
    if (active) term.focus();

    return () => {
      resizeObserver.disconnect();
      shell.dispose();
      term.dispose();
      termRef.current = null;
      fitRef.current = null;
      searchRef.current = null;
      shellRef.current = null;
    };
    // Intentionally initialize xterm once per tab mount.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  // Apply live preferences changes
  useEffect(() => {
    const term = termRef.current;
    if (!term) return;
    term.options.theme = buildXtermTheme(theme);
    term.options.fontFamily = `"${config.typography.font_family}", "JetBrains Mono", "Fira Code", monospace`;
    term.options.fontSize = config.typography.font_size;
    term.options.lineHeight = config.typography.line_spacing;
    term.options.scrollback = config.terminal.scrollback_limit;
    term.options.cursorStyle = mapCursorShape(config.terminal.cursor_shape);
    term.options.cursorBlink = config.terminal.cursor_blinking;
    try {
      fitRef.current?.fit();
    } catch {
      // ignore
    }
  }, [config, theme]);

  useEffect(() => {
    if (active) {
      requestAnimationFrame(() => {
        try {
          fitRef.current?.fit();
        } catch {
          // ignore
        }
        termRef.current?.focus();
      });
    }
  }, [active]);

  useImperativeHandle(ref, () => ({
    focus: () => termRef.current?.focus(),
    getSelection: () => termRef.current?.getSelection() ?? '',
    hasSelection: () => termRef.current?.hasSelection() ?? false,
    selectAll: () => termRef.current?.selectAll(),
    clear: () => shellRef.current?.triggerClear(),
    pasteText: (text: string) => shellRef.current?.handleInput(text),
    runCommand: (cmd: string) => shellRef.current?.runCommand(cmd),
    findNext: (query: string, caseSensitive: boolean) => {
      if (!searchRef.current || !query) return false;
      return searchRef.current.findNext(query, {
        regex: false,
        caseSensitive,
        incremental: false,
      });
    },
    findPrevious: (query: string, caseSensitive: boolean) => {
      if (!searchRef.current || !query) return false;
      return searchRef.current.findPrevious(query, {
        regex: false,
        caseSensitive,
        incremental: false,
      });
    },
    clearSearch: () => {
      searchRef.current?.clearDecorations();
      termRef.current?.clearSelection();
    },
    isRunningCommand: () => shellRef.current?.isRunningCommand() ?? false,
    isExited: () => shellRef.current?.isExited() ?? false,
    getCwd: () => shellRef.current?.getCwd() ?? startDirectory,
    dispose: () => {
      shellRef.current?.dispose();
    },
  }));

  return (
    <div
      className={`terminal-pane ${focused ? 'focused' : ''}`}
      onMouseDown={() => onFocus?.()}
    >
      {showPaneClose && (
        <button
          type="button"
          className="pane-close-btn"
          title="Fermer ce panneau"
          onClick={(e) => {
            e.stopPropagation();
            onClosePane?.();
          }}
        >
          ×
        </button>
      )}
      <div className="terminal-host" ref={hostRef} />
    </div>
  );
});
