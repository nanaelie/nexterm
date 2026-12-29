import { parse as parseToml, stringify as stringifyToml } from 'smol-toml';
import {
  DEFAULT_THEME,
  cybersecurity,
  isColor,
  isValidTheme,
  type Theme,
} from './themes';
import {
  defaultShortcuts,
  sanitizeShortcuts,
  type ShortcutConfig,
} from './shortcuts';

export const FONT_SIZE_RANGE: [number, number] = [6, 72];
export const LINE_SPACING_RANGE: [number, number] = [1.0, 2.0];
export const SCROLLBACK_RANGE: [number, number] = [0, 1_000_000];
export const PADDING_RANGE: [number, number] = [0, 64];
export const CURSOR_SHAPES = ['block', 'ibeam', 'underline'] as const;
export const BELL_MODES = ['none', 'audible'] as const;
export const CLOSE_LAST_TAB = ['replace', 'close'] as const;
export const NEW_TAB_DIRECTORY = ['current', 'configured'] as const;

export const AVAILABLE_SHELLS = ['/bin/bash', '/bin/zsh', '/usr/bin/fish', '/bin/sh'];

export const AVAILABLE_FONTS = [
  'JetBrains Mono',
  'Fira Code',
  'Source Code Pro',
  'Ubuntu Mono',
  'Ubuntu Sans Mono',
  'Monospace',
];

export interface TypographyConfig {
  font_family: string;
  font_size: number;
  line_spacing: number;
}

export interface TerminalConfig {
  default_shell: string;
  startup_directory: string;
  scrollback_limit: number;
  cursor_shape: 'block' | 'ibeam' | 'underline';
  cursor_blinking: boolean;
  bell: 'none' | 'audible';
  padding: number;
  login_shell: boolean;
  scroll_on_output: boolean;
  bold_is_bright: boolean;
}

export interface ColorConfig {
  background: string;
  foreground: string;
  cursor: string;
  selection: string;
}

export interface BehaviorConfig {
  confirm_close: boolean;
  close_last_tab: 'replace' | 'close';
  new_terminal_directory: 'current' | 'configured';
  copy_on_selection: boolean;
  close_on_exit: boolean;
}

export interface WindowConfig {
  width: number;
  height: number;
  maximized: boolean;
}

export interface SecurityConfig {
  hud: boolean;
  privilege_alerts: boolean;
  paste_guard: boolean;
  network_panel: boolean;
}

export interface AppConfig {
  theme: string;
  custom_theme?: Theme | null;
  typography: TypographyConfig;
  terminal: TerminalConfig;
  colors: ColorConfig;
  behavior: BehaviorConfig;
  shortcuts: ShortcutConfig;
  window: WindowConfig;
  security: SecurityConfig;
}

export function colorsFromTheme(theme: Theme): ColorConfig {
  return {
    background: theme.terminal_background,
    foreground: theme.terminal_foreground,
    cursor: theme.cursor,
    selection: theme.selection,
  };
}

export function defaultConfig(): AppConfig {
  const base = cybersecurity();
  return {
    theme: DEFAULT_THEME,
    custom_theme: null,
    typography: {
      font_family: 'JetBrains Mono',
      font_size: 13,
      line_spacing: 1.15,
    },
    terminal: {
      default_shell: '/bin/bash',
      startup_directory: '/home/analyst',
      scrollback_limit: 10_000,
      cursor_shape: 'block',
      cursor_blinking: true,
      bell: 'none',
      padding: 10,
      login_shell: true,
      scroll_on_output: false,
      bold_is_bright: false,
    },
    colors: colorsFromTheme(base),
    behavior: {
      confirm_close: true,
      close_last_tab: 'replace',
      new_terminal_directory: 'current',
      copy_on_selection: false,
      close_on_exit: false,
    },
    shortcuts: defaultShortcuts(),
    window: {
      width: 960,
      height: 660,
      maximized: false,
    },
    security: {
      hud: true,
      privilege_alerts: true,
      paste_guard: true,
      network_panel: true,
    },
  };
}

export function cloneConfig(config: AppConfig): AppConfig {
  return JSON.parse(JSON.stringify(config));
}

function checkRange(
  val: number,
  [min, max]: [number, number],
  name: string,
  problems: string[],
): number {
  if (!(typeof val === 'number' && Number.isFinite(val) && val >= min && val <= max)) {
    problems.push(`${name} must be between ${min} and ${max}`);
    if (typeof val === 'number' && val > max) return max;
    return min;
  }
  return val;
}

function checkChoice<T extends string>(
  val: string,
  choices: readonly T[],
  name: string,
  problems: string[],
): T {
  if ((choices as readonly string[]).includes(val)) {
    return val as T;
  }
  problems.push(`${name} must be one of: ${choices.join(', ')}`);
  return choices[0];
}

function checkColor(
  val: string,
  fallback: string,
  name: string,
  problems: string[],
): string {
  if (!isColor(val)) {
    problems.push(`${name} is not a valid color: ${JSON.stringify(val)}`);
    return fallback;
  }
  return val;
}

export function migrateConfig(config: AppConfig): void {
  if (config.theme === 'Light') {
    config.theme = DEFAULT_THEME;
    config.colors = colorsFromTheme(cybersecurity());
  }
  if (
    config.behavior.new_terminal_directory !== 'current' &&
    config.behavior.new_terminal_directory !== 'configured'
  ) {
    config.behavior.new_terminal_directory = 'current';
  }
}

export function sanitizeConfig(config: AppConfig): string[] {
  const problems: string[] = [];
  const defaults = defaultConfig();

  config.typography.font_size = Math.round(
    checkRange(config.typography.font_size, FONT_SIZE_RANGE, 'font_size', problems),
  );
  config.typography.line_spacing = checkRange(
    config.typography.line_spacing,
    LINE_SPACING_RANGE,
    'line_spacing',
    problems,
  );
  if (!config.typography.font_family?.trim()) {
    problems.push('font_family is empty');
    config.typography.font_family = defaults.typography.font_family;
  }

  config.terminal.scrollback_limit = Math.round(
    checkRange(config.terminal.scrollback_limit, SCROLLBACK_RANGE, 'scrollback_limit', problems),
  );
  config.terminal.padding = Math.round(
    checkRange(config.terminal.padding, PADDING_RANGE, 'padding', problems),
  );
  config.terminal.cursor_shape = checkChoice(
    config.terminal.cursor_shape,
    CURSOR_SHAPES,
    'cursor_shape',
    problems,
  );
  config.terminal.bell = checkChoice(config.terminal.bell, BELL_MODES, 'bell', problems);
  if (!config.terminal.default_shell?.startsWith('/')) {
    problems.push('default_shell must be an absolute path');
    config.terminal.default_shell = defaults.terminal.default_shell;
  }
  if (!config.terminal.startup_directory?.startsWith('/')) {
    problems.push('startup_directory must be an absolute path');
    config.terminal.startup_directory = defaults.terminal.startup_directory;
  }

  config.colors.background = checkColor(
    config.colors.background,
    defaults.colors.background,
    'background',
    problems,
  );
  config.colors.foreground = checkColor(
    config.colors.foreground,
    defaults.colors.foreground,
    'foreground',
    problems,
  );
  config.colors.cursor = checkColor(
    config.colors.cursor,
    defaults.colors.cursor,
    'cursor',
    problems,
  );
  config.colors.selection = checkColor(
    config.colors.selection,
    defaults.colors.selection,
    'selection',
    problems,
  );

  config.behavior.close_last_tab = checkChoice(
    config.behavior.close_last_tab,
    CLOSE_LAST_TAB,
    'close_last_tab',
    problems,
  );
  config.behavior.new_terminal_directory = checkChoice(
    config.behavior.new_terminal_directory,
    NEW_TAB_DIRECTORY,
    'new_terminal_directory',
    problems,
  );

  if (config.custom_theme && !isValidTheme(config.custom_theme)) {
    problems.push('custom_theme contains an invalid color or name');
    config.custom_theme = null;
  }

  problems.push(...sanitizeShortcuts(config.shortcuts));
  config.window.width = Math.min(16_000, Math.max(360, config.window.width || 960));
  config.window.height = Math.min(16_000, Math.max(240, config.window.height || 660));

  return problems;
}

const STORAGE_KEY = 'nexterm:config';
const BACKUP_KEY = 'nexterm:config.bak';
const MAX_IMPORT_BYTES = 256 * 1024;
const ALLOWED_SECTIONS = new Set([
  'theme',
  'custom_theme',
  'typography',
  'terminal',
  'colors',
  'behavior',
  'shortcuts',
  'window',
  'security',
  'appearance',
]);

function mergeWithDefaults(partial: Record<string, unknown>): AppConfig {
  const base = defaultConfig();
  return {
    theme: typeof partial.theme === 'string' ? partial.theme : base.theme,
    custom_theme:
      partial.custom_theme && typeof partial.custom_theme === 'object'
        ? (partial.custom_theme as Theme)
        : null,
    typography: { ...base.typography, ...(partial.typography as object) },
    terminal: { ...base.terminal, ...(partial.terminal as object) },
    colors: { ...base.colors, ...(partial.colors as object) },
    behavior: { ...base.behavior, ...(partial.behavior as object) },
    shortcuts: { ...base.shortcuts, ...(partial.shortcuts as object) },
    window: { ...base.window, ...(partial.window as object) },
    security: { ...base.security, ...(partial.security as object) },
  };
}

export function loadConfig(): { config: AppConfig; warnings: string[] } {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (!raw) return { config: defaultConfig(), warnings: [] };
    const parsed = JSON.parse(raw) as Record<string, unknown>;
    const config = mergeWithDefaults(parsed);
    migrateConfig(config);
    const warnings = sanitizeConfig(config);
    if (warnings.length > 0) {
      localStorage.setItem(BACKUP_KEY, raw);
      warnings[0] = `${warnings[0]}\nThe previous configuration was backed up in local storage.`;
    }
    return { config, warnings };
  } catch (err) {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (raw) localStorage.setItem(BACKUP_KEY, raw);
    return {
      config: defaultConfig(),
      warnings: [`Invalid configuration: ${String(err)}`],
    };
  }
}

export function saveConfig(config: AppConfig): void {
  localStorage.setItem(STORAGE_KEY, JSON.stringify(config));
}

export function exportConfigToml(config: AppConfig): string {
  const serializable: Record<string, unknown> = {
    theme: config.theme,
    ...(config.custom_theme ? { custom_theme: config.custom_theme } : {}),
    typography: config.typography,
    terminal: config.terminal,
    colors: config.colors,
    behavior: config.behavior,
    shortcuts: config.shortcuts,
    window: config.window,
    security: config.security,
  };
  return stringifyToml(serializable);
}

export function importConfigToml(
  text: string,
  currentShell: string,
): { ok: true; config: AppConfig; notes: string[] } | { ok: false; error: string } {
  if (text.length > MAX_IMPORT_BYTES) {
    return { ok: false, error: 'File is larger than 256 KiB.' };
  }
  let table: Record<string, unknown>;
  try {
    table = parseToml(text) as Record<string, unknown>;
  } catch (err) {
    return { ok: false, error: String(err) };
  }
  const keys = Object.keys(table);
  if (keys.length === 0) {
    return { ok: false, error: 'The file is empty.' };
  }
  const unknown = keys.find((k) => !ALLOWED_SECTIONS.has(k));
  if (unknown) {
    return { ok: false, error: `Not a Nexterm configuration (unknown entry "${unknown}").` };
  }

  const config = mergeWithDefaults(table);
  migrateConfig(config);
  const problems = sanitizeConfig(config);
  if (problems.length > 0) {
    return { ok: false, error: problems.join('\n') };
  }

  const notes: string[] = [];
  if (
    config.terminal.default_shell !== currentShell &&
    !AVAILABLE_SHELLS.includes(config.terminal.default_shell)
  ) {
    notes.push(
      `The shell ${config.terminal.default_shell} is not listed on this system and was not applied.`,
    );
    config.terminal.default_shell = currentShell;
  }

  return { ok: true, config, notes };
}
