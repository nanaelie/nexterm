import type { AppConfig } from '../config';

export const DEFAULT_THEME = 'Cybersecurity';

export interface Theme {
  name: string;
  background: string;
  secondary: string;
  foreground: string;
  muted?: string | null;
  accent: string;
  border: string;
  terminal_background: string;
  terminal_foreground: string;
  cursor: string;
  selection: string;
  ansi: string[];
}

const CUSTOM_THEMES_KEY = 'nexterm:custom-themes';

export function isColor(value: string): boolean {
  if (!value || typeof value !== 'string') return false;
  const trimmed = value.trim();
  if (!trimmed || trimmed.includes(';') || trimmed.includes('{') || trimmed.includes('}')) {
    return false;
  }
  if (/^#([0-9a-fA-F]{3}|[0-9a-fA-F]{4}|[0-9a-fA-F]{6}|[0-9a-fA-F]{8})$/.test(trimmed)) {
    return true;
  }
  if (typeof CSS !== 'undefined' && typeof CSS.supports === 'function') {
    return CSS.supports('color', trimmed);
  }
  return /^(rgb|rgba|hsl|hsla)\(/.test(trimmed);
}

export function isValidTheme(theme: Theme): boolean {
  if (!theme || typeof theme !== 'object') return false;
  if (typeof theme.name !== 'string' || !theme.name.trim()) return false;
  if (!Array.isArray(theme.ansi) || theme.ansi.length !== 16) return false;
  const fields: (string | null | undefined)[] = [
    theme.background,
    theme.secondary,
    theme.foreground,
    theme.accent,
    theme.border,
    theme.terminal_background,
    theme.terminal_foreground,
    theme.cursor,
    theme.selection,
    theme.muted,
    ...theme.ansi,
  ];
  return fields.every((c) => c === undefined || c === null || isColor(c));
}

function makeTheme(
  name: string,
  [background, secondary, foreground, muted, accent, border]: [string, string, string, string, string, string],
  [cursor, selection]: [string, string],
  ansi: string[],
): Theme {
  return {
    name,
    background,
    secondary,
    foreground,
    muted,
    accent,
    border,
    terminal_background: background,
    terminal_foreground: foreground,
    cursor,
    selection,
    ansi,
  };
}

export function cybersecurity(): Theme {
  return makeTheme(
    DEFAULT_THEME,
    ['#080d0a', '#0f1a14', '#e6f5ed', '#82968b', '#00ff9f', '#1b3026'],
    ['#00ff9f', '#1f4d37'],
    [
      '#1b2620', '#ff4d6d', '#00cc7f', '#ffbd4a', '#4aa8ff', '#c38bff', '#2fd6d0', '#c5d6cd',
      '#5a6e63', '#ff7a91', '#00ff9f', '#ffd27f', '#82c4ff', '#d9b3ff', '#6ff2ec', '#f4fff9',
    ],
  );
}

export function builtins(): Theme[] {
  return [
    cybersecurity(),
    makeTheme(
      'Midnight',
      ['#07111f', '#0d1b2a', '#dce8f5', '#7d90a8', '#58a6ff', '#1f3b5c'],
      ['#58a6ff', '#24476e'],
      [
        '#16263a', '#ff6b6b', '#5fd38d', '#e3b341', '#58a6ff', '#bc8cff', '#39c5cf', '#c0cfe0',
        '#546a85', '#ff9b9b', '#8ff0b0', '#f5d076', '#8cc4ff', '#d7b8ff', '#76e3ea', '#f5faff',
      ],
    ),
    makeTheme(
      'Dracula',
      ['#282a36', '#343746', '#f8f8f2', '#9aa0bc', '#bd93f9', '#44475a'],
      ['#ff79c6', '#44475a'],
      [
        '#21222c', '#ff5555', '#50fa7b', '#f1fa8c', '#bd93f9', '#ff79c6', '#8be9fd', '#f8f8f2',
        '#6272a4', '#ff6e6e', '#69ff94', '#ffffa5', '#d6acff', '#ff92df', '#a4ffff', '#ffffff',
      ],
    ),
    makeTheme(
      'Nord',
      ['#2e3440', '#3b4252', '#d8dee9', '#8f9bb3', '#88c0d0', '#4c566a'],
      ['#88c0d0', '#4c566a'],
      [
        '#3b4252', '#bf616a', '#a3be8c', '#ebcb8b', '#81a1c1', '#b48ead', '#88c0d0', '#e5e9f0',
        '#616e88', '#d57780', '#b7d19f', '#f4dca6', '#9bbbdc', '#caa6c4', '#8fdcd9', '#eceff4',
      ],
    ),
    makeTheme(
      'Amber',
      ['#110d07', '#1c160c', '#f3e3c3', '#9c8a68', '#ffb000', '#3a2d14'],
      ['#ffb000', '#4a3810'],
      [
        '#241d10', '#ff5f4d', '#9fc93c', '#ffb000', '#6c9ef8', '#d58bd0', '#4fc1b0', '#e0d0ae',
        '#6e6047', '#ff8a7a', '#bfe85f', '#ffd060', '#9cc0ff', '#efb0ea', '#83e3d3', '#fff6e0',
      ],
    ),
  ];
}

export function isBuiltin(name: string): boolean {
  return builtins().some((theme) => theme.name === name);
}

export function loadCustomThemes(): { themes: Theme[]; errors: string[] } {
  const themes: Theme[] = [];
  const errors: string[] = [];
  try {
    const raw = localStorage.getItem(CUSTOM_THEMES_KEY);
    if (!raw) return { themes, errors };
    const parsed = JSON.parse(raw);
    if (!Array.isArray(parsed)) return { themes, errors: ['Invalid stored custom themes.'] };
    for (const item of parsed) {
      if (isValidTheme(item)) {
        themes.push(item);
      } else {
        errors.push(`Invalid custom theme: ${item?.name ?? 'unnamed'}`);
      }
    }
    themes.sort((a, b) => a.name.localeCompare(b.name));
  } catch {
    errors.push('Could not read saved custom themes.');
  }
  return { themes, errors };
}

export function saveCustomTheme(theme: Theme): string {
  const copy: Theme = { ...theme, ansi: [...theme.ansi] };
  if (isBuiltin(copy.name)) {
    copy.name = `${copy.name} (custom)`;
  }
  const { themes } = loadCustomThemes();
  const next = themes.filter((t) => t.name !== copy.name);
  next.push(copy);
  localStorage.setItem(CUSTOM_THEMES_KEY, JSON.stringify(next));
  return `~/.config/nexterm/themes/${copy.name.toLowerCase().replace(/[^a-z0-9]/g, '-')}.toml`;
}

export function availableThemes(config: AppConfig): { themes: Theme[]; errors: string[] } {
  const themes = builtins();
  const { themes: custom, errors } = loadCustomThemes();
  const candidates = [...custom];
  if (config.custom_theme) {
    candidates.push(config.custom_theme);
  }
  for (const theme of candidates) {
    if (!themes.some((known) => known.name === theme.name)) {
      themes.push(theme);
    }
  }
  return { themes, errors };
}

export function resolveTheme(config: AppConfig): Theme {
  const embedded =
    config.custom_theme &&
    config.custom_theme.name === config.theme &&
    !isBuiltin(config.custom_theme.name)
      ? config.custom_theme
      : null;

  const base =
    embedded ??
    availableThemes(config).themes.find((theme) => theme.name === config.theme) ??
    cybersecurity();

  return {
    ...base,
    ansi: [...base.ansi],
    terminal_background: config.colors.background,
    terminal_foreground: config.colors.foreground,
    cursor: config.colors.cursor,
    selection: config.colors.selection,
  };
}

export function applyThemeCss(theme: Theme, padding: number): void {
  const root = document.documentElement;
  const muted = theme.muted ?? theme.foreground;
  root.style.setProperty('--bg', theme.background);
  root.style.setProperty('--secondary', theme.secondary);
  root.style.setProperty('--fg', theme.foreground);
  root.style.setProperty('--muted', muted);
  root.style.setProperty('--accent', theme.accent);
  root.style.setProperty('--border', theme.border);
  root.style.setProperty('--terminal-bg', theme.terminal_background);
  root.style.setProperty('--terminal-fg', theme.terminal_foreground);
  root.style.setProperty('--cursor', theme.cursor);
  root.style.setProperty('--selection', theme.selection);
  root.style.setProperty('--terminal-padding', `${padding}px`);
  root.style.setProperty('--accent-soft', hexToRgba(theme.accent, 0.12));
  root.style.setProperty('--accent-mid', hexToRgba(theme.accent, 0.4));
  root.style.setProperty('--muted-soft', hexToRgba(muted, 0.55));
}

function hexToRgba(color: string, alpha: number): string {
  const m = color.trim().match(/^#([0-9a-fA-F]{6})/);
  if (!m) return color;
  const r = parseInt(m[1].slice(0, 2), 16);
  const g = parseInt(m[1].slice(2, 4), 16);
  const b = parseInt(m[1].slice(4, 6), 16);
  return `rgba(${r}, ${g}, ${b}, ${alpha})`;
}
