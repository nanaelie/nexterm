export interface Snippet {
  id: string;
  name: string;
  command: string;
  category: string;
}

export interface SshProfile {
  id: string;
  name: string;
  host: string;
  user: string;
  port: number;
  note?: string;
}

const SNIPPETS_KEY = 'nexterm:snippets';
const SSH_KEY = 'nexterm:ssh-profiles';

const DEFAULT_SNIPPETS: Snippet[] = [
  { id: 's1', name: 'Listening ports', command: 'ss -tulpn', category: 'Network' },
  { id: 's2', name: 'Network interfaces', command: 'ip addr', category: 'Network' },
  { id: 's3', name: 'Git compact log', command: 'git log --oneline -5', category: 'Git' },
  { id: 's4', name: 'Git status', command: 'git status', category: 'Git' },
  { id: 's5', name: 'Generate UUID', command: 'uuid', category: 'Dev' },
  { id: 's6', name: 'SHA-256 hash', command: 'sha256 nexterm', category: 'Security' },
  { id: 's7', name: 'ANSI palette', command: 'colors', category: 'Theme' },
  { id: 's8', name: 'Project tree', command: 'tree ~', category: 'Files' },
  { id: 's9', name: 'Current timestamp', command: 'timestamp', category: 'Dev' },
  { id: 's10', name: 'Simulate root alert', command: 'sudo -i', category: 'Security' },
];

const DEFAULT_SSH: SshProfile[] = [
  {
    id: 'p1',
    name: 'Production API',
    user: 'deploy',
    host: 'api.example.internal',
    port: 22,
    note: 'Read-only bastion session (sandbox)',
  },
  {
    id: 'p2',
    name: 'Staging Node',
    user: 'admin',
    host: 'staging.nexterm.dev',
    port: 2222,
    note: 'Preview environment',
  },
];

export function loadSnippets(): Snippet[] {
  try {
    const raw = localStorage.getItem(SNIPPETS_KEY);
    if (!raw) return DEFAULT_SNIPPETS;
    const parsed = JSON.parse(raw);
    return Array.isArray(parsed) ? parsed : DEFAULT_SNIPPETS;
  } catch {
    return DEFAULT_SNIPPETS;
  }
}

export function saveSnippets(list: Snippet[]): void {
  localStorage.setItem(SNIPPETS_KEY, JSON.stringify(list));
}

export function loadSshProfiles(): SshProfile[] {
  try {
    const raw = localStorage.getItem(SSH_KEY);
    if (!raw) return DEFAULT_SSH;
    const parsed = JSON.parse(raw);
    return Array.isArray(parsed) ? parsed : DEFAULT_SSH;
  } catch {
    return DEFAULT_SSH;
  }
}

export function saveSshProfiles(list: SshProfile[]): void {
  localStorage.setItem(SSH_KEY, JSON.stringify(list));
}
