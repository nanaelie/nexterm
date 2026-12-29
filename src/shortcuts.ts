export interface ShortcutConfig {
  new_tab: string;
  close_tab: string;
  previous_tab: string;
  next_tab: string;
  copy: string;
  paste: string;
  search: string;
  network_panel: string;
  settings: string;
  fullscreen: string;
  font_increase: string;
  font_decrease: string;
  font_reset: string;
}

export type ShortcutAction = keyof ShortcutConfig;

export interface ShortcutMeta {
  field: ShortcutAction;
  action: string;
  label: string;
  defaultAccel: string;
}

export const SHORTCUT_DEFS: ShortcutMeta[] = [
  { field: 'new_tab', action: 'new-tab', label: 'New tab', defaultAccel: '<Control><Shift>t' },
  { field: 'close_tab', action: 'close-tab', label: 'Close tab', defaultAccel: '<Control><Shift>w' },
  { field: 'previous_tab', action: 'previous-tab', label: 'Previous tab', defaultAccel: '<Control>Page_Up' },
  { field: 'next_tab', action: 'next-tab', label: 'Next tab', defaultAccel: '<Control>Page_Down' },
  { field: 'copy', action: 'copy', label: 'Copy', defaultAccel: '<Control><Shift>c' },
  { field: 'paste', action: 'paste', label: 'Paste', defaultAccel: '<Control><Shift>v' },
  { field: 'search', action: 'search', label: 'Search', defaultAccel: '<Control><Shift>f' },
  { field: 'network_panel', action: 'network-panel', label: 'Network panel', defaultAccel: '<Control><Shift>n' },
  { field: 'settings', action: 'settings', label: 'Settings', defaultAccel: '<Control>comma' },
  { field: 'fullscreen', action: 'fullscreen', label: 'Fullscreen', defaultAccel: 'F11' },
  { field: 'font_increase', action: 'font-increase', label: 'Larger font', defaultAccel: '<Control>plus' },
  { field: 'font_decrease', action: 'font-decrease', label: 'Smaller font', defaultAccel: '<Control>minus' },
  { field: 'font_reset', action: 'font-reset', label: 'Reset font size', defaultAccel: '<Control>0' },
];

export function defaultShortcuts(): ShortcutConfig {
  return {
    new_tab: '<Control><Shift>t',
    close_tab: '<Control><Shift>w',
    previous_tab: '<Control>Page_Up',
    next_tab: '<Control>Page_Down',
    copy: '<Control><Shift>c',
    paste: '<Control><Shift>v',
    search: '<Control><Shift>f',
    network_panel: '<Control><Shift>n',
    settings: '<Control>comma',
    fullscreen: 'F11',
    font_increase: '<Control>plus',
    font_decrease: '<Control>minus',
    font_reset: '<Control>0',
  };
}

const SAFE_WITH_CONTROL = new Set([
  'page_up',
  'page_down',
  'plus',
  'minus',
  'equal',
  'comma',
  'period',
  'tab',
  'insert',
  'home',
  'end',
  'kp_add',
  'kp_subtract',
]);

export function normalizeShortcut(accel: string): { ok: true; key: string } | { ok: false; reason: string } {
  let control = false;
  let shift = false;
  let alt = false;
  let rest = accel;

  while (rest.startsWith('<')) {
    const close = rest.indexOf('>');
    if (close === -1) return { ok: false, reason: 'malformed shortcut' };
    const modifier = rest.slice(1, close).toLowerCase();
    if (modifier === 'control' || modifier === 'primary' || modifier === 'ctrl') {
      control = true;
    } else if (modifier === 'shift') {
      shift = true;
    } else if (modifier === 'alt') {
      alt = true;
    } else {
      return { ok: false, reason: 'only Ctrl, Shift and Alt are supported' };
    }
    rest = rest.slice(close + 1);
  }

  const key = rest.toLowerCase();
  if (!key || !/^[a-z0-9_]+$/.test(key)) {
    return { ok: false, reason: 'unsupported key' };
  }

  const fnMatch = key.match(/^f(\d+)$/);
  const isFunctionKey =
    fnMatch !== null && Number(fnMatch[1]) >= 1 && Number(fnMatch[1]) <= 12;
  const safeWithControl = /^\d+$/.test(key) || SAFE_WITH_CONTROL.has(key);

  if (!(isFunctionKey || (control && (shift || alt || safeWithControl)))) {
    return {
      ok: false,
      reason: 'use Ctrl+Shift, Ctrl+Alt or a function key to avoid shell conflicts',
    };
  }

  return { ok: true, key: `${control}${shift}${alt}${key}` };
}

export function sanitizeShortcuts(config: ShortcutConfig): string[] {
  const problems: string[] = [];
  const seen = new Set<string>();
  for (const def of SHORTCUT_DEFS) {
    const accel = config[def.field];
    if (!accel) continue;
    const res = normalizeShortcut(accel);
    if (!res.ok) {
      problems.push(`Shortcut "${def.label}" (${accel}): ${res.reason}`);
      config[def.field] = '';
    } else if (seen.has(res.key)) {
      problems.push(`Shortcut "${def.label}" (${accel}): already used by another action`);
      config[def.field] = '';
    } else {
      seen.add(res.key);
    }
  }
  return problems;
}

const KEY_LABELS: Record<string, string> = {
  page_up: 'PageUp',
  page_down: 'PageDown',
  plus: '+',
  minus: '−',
  equal: '=',
  comma: ',',
  period: '.',
  kp_add: 'Num+',
  kp_subtract: 'Num−',
  tab: 'Tab',
  insert: 'Ins',
  home: 'Home',
  end: 'End',
};

export function formatAccel(accel: string): string {
  if (!accel) return 'Disabled';
  const parts: string[] = [];
  let rest = accel;
  while (rest.startsWith('<')) {
    const close = rest.indexOf('>');
    if (close === -1) return 'Disabled';
    const mod = rest.slice(1, close).toLowerCase();
    if (mod === 'control' || mod === 'primary' || mod === 'ctrl') parts.push('Ctrl');
    else if (mod === 'shift') parts.push('Shift');
    else if (mod === 'alt') parts.push('Alt');
    rest = rest.slice(close + 1);
  }
  const lower = rest.toLowerCase();
  const displayKey =
    KEY_LABELS[lower] ?? (lower.length === 1 ? lower.toUpperCase() : rest.toUpperCase());
  parts.push(displayKey);
  return parts.join('+');
}

export function keyEventToAccel(e: KeyboardEvent): string | null {
  const key = e.key;
  if (['Shift', 'Control', 'Alt', 'Meta', 'Super'].includes(key)) {
    return null;
  }
  let name = key;
  if (key === 'PageUp') name = 'Page_Up';
  else if (key === 'PageDown') name = 'Page_Down';
  else if (key === '+') name = 'plus';
  else if (key === '-') name = 'minus';
  else if (key === '=') name = 'equal';
  else if (key === ',') name = 'comma';
  else if (key === '.') name = 'period';
  else if (key === ' ') name = 'space';
  else if (key.length === 1) name = key.toLowerCase();
  else if (/^F([1-9]|1[0-2])$/.test(key)) name = key;
  else name = key;

  let prefix = '';
  if (e.ctrlKey || e.metaKey) prefix += '<Control>';
  if (e.shiftKey && !(key === '+' && !e.altKey && (e.ctrlKey || e.metaKey))) {
    prefix += '<Shift>';
  }
  if (e.altKey) prefix += '<Alt>';
  return `${prefix}${name}`;
}

export function matchesShortcut(e: KeyboardEvent, accel: string): boolean {
  if (!accel) return false;
  let wantCtrl = false;
  let wantShift = false;
  let wantAlt = false;
  let rest = accel;
  while (rest.startsWith('<')) {
    const close = rest.indexOf('>');
    if (close === -1) return false;
    const mod = rest.slice(1, close).toLowerCase();
    if (mod === 'control' || mod === 'primary' || mod === 'ctrl') wantCtrl = true;
    else if (mod === 'shift') wantShift = true;
    else if (mod === 'alt') wantAlt = true;
    rest = rest.slice(close + 1);
  }
  const wantKey = rest.toLowerCase();
  const hasCtrl = e.ctrlKey || e.metaKey;
  const hasAlt = e.altKey;
  const hasShift = e.shiftKey;

  if (wantCtrl !== hasCtrl || wantAlt !== hasAlt) return false;

  const evKey = e.key.toLowerCase();
  const evCode = e.code.toLowerCase();

  // Special handling for font zoom plus/minus/equal on keyboards where '+' requires Shift.
  if (wantKey === 'plus' && !wantShift) {
    return (evKey === '+' || evKey === '=' || evCode === 'equal' || evCode === 'numpadadd');
  }
  if (wantKey === 'minus' && !wantShift) {
    return (evKey === '-' || evCode === 'minus' || evCode === 'numpadsubtract');
  }
  if (wantKey === 'equal' && !wantShift) {
    return evKey === '=' || evCode === 'equal';
  }
  if (wantKey === 'page_up') return wantShift === hasShift && evKey === 'pageup';
  if (wantKey === 'page_down') return wantShift === hasShift && evKey === 'pagedown';
  if (wantKey === 'comma') return wantShift === hasShift && evKey === ',';
  if (wantKey === 'period') return wantShift === hasShift && evKey === '.';
  if (wantKey === 'kp_add') return wantShift === hasShift && evCode === 'numpadadd';
  if (wantKey === 'kp_subtract') return wantShift === hasShift && evCode === 'numpadsubtract';

  return wantShift === hasShift && evKey === wantKey;
}
