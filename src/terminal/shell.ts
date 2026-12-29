import { parseSshDestination, type SessionState } from '../security/privilege';
import { getNetworkSnapshot, shortenHome } from '../security/network';

export interface FsNode {
  type: 'dir' | 'file';
  content?: string;
  children?: Record<string, FsNode>;
}

export interface ShellCallbacks {
  write: (data: string) => void;
  clear: () => void;
  onCwdChange: (cwd: string) => void;
  onTitleChange: (title: string) => void;
  onSessionChange: (session: SessionState) => void;
  onRunningChange: (command: string | null) => void;
  onExit: (code: number) => void;
}

const HOME_DIR = '/home/analyst';
const USER = 'analyst';
const HOST = 'nexterm-web';
const HISTORY_KEY = 'nexterm:shell-history';

function loadHistory(): string[] {
  try {
    const raw = localStorage.getItem(HISTORY_KEY);
    if (!raw) return [];
    const parsed = JSON.parse(raw);
    return Array.isArray(parsed) ? parsed.slice(-200) : [];
  } catch {
    return [];
  }
}

function saveHistory(items: string[]): void {
  try {
    localStorage.setItem(HISTORY_KEY, JSON.stringify(items.slice(-200)));
  } catch {
    // Ignore storage quota issues.
  }
}

function createInitialFs(): FsNode {
  return {
    type: 'dir',
    children: {
      bin: {
        type: 'dir',
        children: {
          bash: { type: 'file', content: '[binary]' },
          sh: { type: 'file', content: '[binary]' },
          zsh: { type: 'file', content: '[binary]' },
        },
      },
      etc: {
        type: 'dir',
        children: {
          shells: {
            type: 'file',
            content: '/bin/sh\n/bin/bash\n/bin/zsh\n/usr/bin/fish\n',
          },
          hostname: { type: 'file', content: `${HOST}\n` },
          hosts: {
            type: 'file',
            content: `127.0.0.1 localhost\n::1 localhost\n127.0.1.1 ${HOST}\n`,
          },
          'os-release': {
            type: 'file',
            content:
              'NAME="Nexterm Web"\nPRETTY_NAME="Nexterm Developer Sandbox"\nID=nexterm\nVERSION_ID="0.2.0"\n',
          },
        },
      },
      home: {
        type: 'dir',
        children: {
          analyst: {
            type: 'dir',
            children: {
              'README.txt': {
                type: 'file',
                content:
                  'Welcome to Nexterm.\n' +
                  'Interactive browser sandbox with real developer utilities.\n\n' +
                  'Try these commands:\n' +
                  '  help              List all available commands\n' +
                  '  uuid              Generate a real UUID v4\n' +
                  '  sha256 "hello"    Compute SHA-256 digest (Web Crypto)\n' +
                  '  base64 enc "hi"   Encode / decode Base64\n' +
                  '  jwt <token>       Decode a JWT header and payload\n' +
                  '  json \'{"a":1}\'   Pretty-print and validate JSON\n' +
                  '  timestamp         Convert Unix timestamps <-> ISO dates\n' +
                  '  git status        Inspect sample repository state\n' +
                  '  sudo -i           Trigger ROOT alert (red frame)\n' +
                  '  ssh admin@host    Trigger SSH alert (orange frame)\n\n' +
                  'Shortcuts:\n' +
                  '  Ctrl+Shift+P      Command Palette\n' +
                  '  Ctrl+Shift+D      Split pane right\n' +
                  '  Ctrl+Shift+E      Split pane down\n' +
                  '  Ctrl+Shift+B      Toggle Snippets / SSH / Network drawer\n' +
                  '  Ctrl+Shift+F      Search terminal scrollback\n' +
                  '  Ctrl+,            Settings & themes\n',
              },
              '.bashrc': {
                type: 'file',
                content: '# Nexterm shell profile\nexport EDITOR=vim\nexport TERM=xterm-256color\n',
              },
              'sample.json': {
                type: 'file',
                content: '{"app":"nexterm","pwa":true,"themes":["Cybersecurity","Midnight","Dracula","Nord","Amber"]}\n',
              },
              notes: {
                type: 'dir',
                children: {
                  'audit.md': {
                    type: 'file',
                    content:
                      '# Security Checklist\n- Verify exposed ports in Network panel\n- Check SSH destination before connecting\n- Paste Guard checks multi-line pastes & secret keys\n',
                  },
                },
              },
              scripts: {
                type: 'dir',
                children: {
                  'colors.sh': {
                    type: 'file',
                    content: '#!/bin/bash\n# Run "colors" to inspect ANSI 16-color palette\n',
                  },
                },
              },
            },
          },
        },
      },
      tmp: { type: 'dir', children: {} },
      usr: {
        type: 'dir',
        children: {
          bin: {
            type: 'dir',
            children: {
              fish: { type: 'file', content: '[binary]' },
            },
          },
        },
      },
      var: {
        type: 'dir',
        children: {
          log: {
            type: 'dir',
            children: {
              'auth.log': {
                type: 'file',
                content:
                  'Dec 29 08:30:01 nexterm-web session: opened for analyst\n' +
                  'Dec 29 08:35:14 nexterm-web network: sandbox online\n',
              },
            },
          },
        },
      },
    },
  };
}

function normalizePath(cwd: string, target: string): string {
  if (!target || target === '~') return HOME_DIR;
  let expanded = target;
  if (expanded.startsWith('~/')) {
    expanded = `${HOME_DIR}${expanded.slice(1)}`;
  }
  const base = expanded.startsWith('/') ? [] : cwd.split('/').filter(Boolean);
  for (const part of expanded.split('/')) {
    if (!part || part === '.') continue;
    if (part === '..') base.pop();
    else base.push(part);
  }
  return '/' + base.join('/');
}

function splitTokens(input: string): string[] {
  const tokens: string[] = [];
  let cur = '';
  let quote: "'" | '"' | null = null;
  let esc = false;
  for (const ch of input) {
    if (esc) {
      cur += ch;
      esc = false;
      continue;
    }
    if (ch === '\\' && quote !== "'") {
      esc = true;
      continue;
    }
    if (quote) {
      if (ch === quote) quote = null;
      else cur += ch;
      continue;
    }
    if (ch === "'" || ch === '"') {
      quote = ch;
      continue;
    }
    if (/\s/.test(ch)) {
      if (cur) {
        tokens.push(cur);
        cur = '';
      }
      continue;
    }
    cur += ch;
  }
  if (cur) tokens.push(cur);
  return tokens;
}

const KNOWN_COMMANDS = [
  'alias', 'base64', 'cat', 'cd', 'clear', 'colors', 'cp', 'curl', 'date', 'df',
  'echo', 'env', 'exit', 'export', 'find', 'free', 'git', 'grep', 'head', 'help',
  'hex', 'history', 'hostname', 'id', 'ip', 'json', 'jwt', 'ls', 'mkdir', 'mv',
  'neofetch', 'ping', 'ps', 'pwd', 'rm', 'seq', 'sha256', 'sleep', 'sort', 'ss',
  'ssh', 'su', 'sudo', 'tail', 'timestamp', 'touch', 'tree', 'uname', 'uniq', 'url',
  'uuid', 'wc', 'which', 'whoami',
];

export class SandboxShell {
  private fs: FsNode;
  private cwd: string;
  private shellPath: string;
  private session: SessionState = { kind: 'local' };
  private env: Record<string, string>;
  private aliases: Record<string, string> = { ll: 'ls -la', gs: 'git status' };
  private history: string[];
  private historyIdx: number;
  private line = '';
  private cursor = 0;
  private runningTimer: number | null = null;
  private runningCmd: string | null = null;
  private exited = false;
  private cb: ShellCallbacks;

  constructor(shellPath: string, startDir: string, cb: ShellCallbacks) {
    this.fs = createInitialFs();
    this.shellPath = shellPath || '/bin/bash';
    this.cwd = this.getNode(startDir)?.type === 'dir' ? startDir : HOME_DIR;
    this.cb = cb;
    this.history = loadHistory();
    this.historyIdx = this.history.length;
    this.env = {
      USER,
      HOME: HOME_DIR,
      SHELL: this.shellPath,
      TERM: 'xterm-256color',
      PWD: this.cwd,
      HOSTNAME: HOST,
      PATH: '/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin',
    };
  }

  public start(): void {
    this.cb.onCwdChange(this.cwd);
    this.cb.onTitleChange(this.title());
    this.cb.onSessionChange(this.session);
    this.cb.onRunningChange(null);
    this.cb.write(
      `\x1b[38;5;48mNexterm\x1b[0m (${this.shellPath}) — tapez \x1b[1mhelp\x1b[0m pour les commandes · \x1b[2mCtrl+Shift+P palette\x1b[0m\r\n`,
    );
    this.prompt();
  }

  public dispose(): void {
    if (this.runningTimer !== null) {
      window.clearTimeout(this.runningTimer);
      this.runningTimer = null;
    }
  }

  public runCommand(cmd: string): void {
    if (this.exited || this.runningCmd) return;
    this.line = '';
    this.cursor = 0;
    this.cb.write(cmd + '\r\n');
    if (cmd.trim()) {
      this.history.push(cmd);
      saveHistory(this.history);
      this.historyIdx = this.history.length;
    }
    void this.executeLine(cmd).then((asyncStarted) => {
      if (!asyncStarted && !this.exited) this.prompt();
    });
  }

  public isRunningCommand(): boolean {
    return this.runningCmd !== null;
  }

  public isExited(): boolean {
    return this.exited;
  }

  public getCwd(): string {
    return this.cwd;
  }

  private getUser(): string {
    if (this.session.kind === 'root') return 'root';
    if (this.session.kind === 'ssh' && this.session.target?.includes('@')) {
      return this.session.target.split('@')[0];
    }
    return USER;
  }

  private getHost(): string {
    if (this.session.kind === 'ssh' && this.session.target) {
      const parts = this.session.target.split('@');
      return parts[parts.length - 1] || 'remote';
    }
    return HOST;
  }

  private title(): string {
    return `${this.getUser()}@${this.getHost()}: ${shortenHome(this.cwd, HOME_DIR)}`;
  }

  private prompt(): void {
    const user = this.getUser();
    const host = this.getHost();
    const shortCwd = shortenHome(this.cwd, HOME_DIR);
    if (this.session.kind === 'root') {
      this.cb.write(`\x1b[1;31m${user}@${host}\x1b[0m:\x1b[1;34m${shortCwd}\x1b[0m# `);
    } else if (this.session.kind === 'ssh') {
      this.cb.write(`\x1b[1;33m${user}@${host}\x1b[0m:\x1b[1;34m${shortCwd}\x1b[0m$ `);
    } else {
      this.cb.write(`\x1b[1;32m${user}@${host}\x1b[0m:\x1b[1;34m${shortCwd}\x1b[0m$ `);
    }
  }

  private redrawLine(): void {
    const tail = this.line.slice(this.cursor);
    this.cb.write(`\r\x1b[2K`);
    this.prompt();
    this.cb.write(this.line);
    if (tail.length > 0) {
      this.cb.write(`\x1b[${tail.length}D`);
    }
  }

  private getNode(path: string): FsNode | null {
    const norm = normalizePath('/', path);
    if (norm === '/') return this.fs;
    const parts = norm.split('/').filter(Boolean);
    let node: FsNode = this.fs;
    for (const part of parts) {
      if (node.type !== 'dir' || !node.children?.[part]) return null;
      node = node.children[part];
    }
    return node;
  }

  private getParent(path: string): { parent: FsNode; name: string } | null {
    const norm = normalizePath(this.cwd, path);
    if (norm === '/') return null;
    const idx = norm.lastIndexOf('/');
    const parentPath = idx <= 0 ? '/' : norm.slice(0, idx);
    const name = norm.slice(idx + 1);
    const parent = this.getNode(parentPath);
    if (!parent || parent.type !== 'dir' || !parent.children) return null;
    return { parent, name };
  }

  public handleInput(data: string): void {
    if (this.exited) return;

    if (this.runningCmd) {
      if (data === '\x03') this.interruptRunning();
      return;
    }

    if (data.startsWith('\x1b[')) {
      if (data === '\x1b[A') {
        if (this.historyIdx > 0) {
          this.historyIdx--;
          this.line = this.history[this.historyIdx] ?? '';
          this.cursor = this.line.length;
          this.redrawLine();
        }
      } else if (data === '\x1b[B') {
        if (this.historyIdx < this.history.length) {
          this.historyIdx++;
          this.line = this.history[this.historyIdx] ?? '';
          this.cursor = this.line.length;
          this.redrawLine();
        }
      } else if (data === '\x1b[C') {
        if (this.cursor < this.line.length) {
          this.cursor++;
          this.cb.write('\x1b[C');
        }
      } else if (data === '\x1b[D') {
        if (this.cursor > 0) {
          this.cursor--;
          this.cb.write('\x1b[D');
        }
      } else if (data === '\x1b[H' || data === '\x1b[1~') {
        this.cursor = 0;
        this.redrawLine();
      } else if (data === '\x1b[F' || data === '\x1b[4~') {
        this.cursor = this.line.length;
        this.redrawLine();
      } else if (data === '\x1b[3~') {
        if (this.cursor < this.line.length) {
          this.line = this.line.slice(0, this.cursor) + this.line.slice(this.cursor + 1);
          this.redrawLine();
        }
      }
      return;
    }

    for (const ch of data) {
      if (ch === '\r' || ch === '\n') {
        this.cb.write('\r\n');
        const cmd = this.line;
        this.line = '';
        this.cursor = 0;
        if (cmd.trim()) {
          this.history.push(cmd);
          saveHistory(this.history);
          this.historyIdx = this.history.length;
        }
        void this.executeLine(cmd).then((asyncStarted) => {
          if (!asyncStarted && !this.exited) this.prompt();
        });
      } else if (ch === '\x7f' || ch === '\b') {
        if (this.cursor > 0) {
          this.line = this.line.slice(0, this.cursor - 1) + this.line.slice(this.cursor);
          this.cursor--;
          this.redrawLine();
        }
      } else if (ch === '\x03') {
        this.cb.write('^C\r\n');
        this.line = '';
        this.cursor = 0;
        this.prompt();
      } else if (ch === '\x04') {
        if (this.line.length === 0) this.exitOrLeaveSession(0);
      } else if (ch === '\x0c') {
        this.cb.clear();
        this.redrawLine();
      } else if (ch === '\x01') {
        this.cursor = 0;
        this.redrawLine();
      } else if (ch === '\x05') {
        this.cursor = this.line.length;
        this.redrawLine();
      } else if (ch === '\x15') {
        this.line = this.line.slice(this.cursor);
        this.cursor = 0;
        this.redrawLine();
      } else if (ch === '\x0b') {
        this.line = this.line.slice(0, this.cursor);
        this.redrawLine();
      } else if (ch === '\x17') {
        // Ctrl+W delete previous word
        const left = this.line.slice(0, this.cursor).replace(/\s*\S+\s*$/, '');
        this.line = left + this.line.slice(this.cursor);
        this.cursor = left.length;
        this.redrawLine();
      } else if (ch === '\t') {
        this.autocomplete();
      } else if (ch >= ' ') {
        this.line = this.line.slice(0, this.cursor) + ch + this.line.slice(this.cursor);
        this.cursor++;
        if (this.cursor === this.line.length) this.cb.write(ch);
        else this.redrawLine();
      }
    }
  }

  public triggerClear(): void {
    if (!this.exited && !this.runningCmd) {
      this.cb.clear();
      this.redrawLine();
    }
  }

  private interruptRunning(): void {
    if (this.runningTimer !== null) {
      window.clearTimeout(this.runningTimer);
      this.runningTimer = null;
    }
    this.runningCmd = null;
    this.cb.onRunningChange(null);
    this.cb.onTitleChange(this.title());
    this.cb.write('^C\r\n');
    this.prompt();
  }

  private autocomplete(): void {
    const before = this.line.slice(0, this.cursor);
    const match = before.match(/(\S+)$/);
    if (!match) return;
    const token = match[1];
    const isFirstWord = before.trim() === token;

    if (isFirstWord && !token.includes('/')) {
      const pool = Array.from(new Set([...KNOWN_COMMANDS, ...Object.keys(this.aliases)])).sort();
      const matches = pool.filter((c) => c.startsWith(token));
      if (matches.length === 1) {
        const rest = matches[0].slice(token.length) + ' ';
        this.line = before + rest + this.line.slice(this.cursor);
        this.cursor += rest.length;
        this.redrawLine();
      } else if (matches.length > 1) {
        this.cb.write('\r\n' + matches.join('  ') + '\r\n');
        this.redrawLine();
      }
      return;
    }

    const slashIdx = token.lastIndexOf('/');
    const dirPart = slashIdx >= 0 ? token.slice(0, slashIdx + 1) : '';
    const prefix = slashIdx >= 0 ? token.slice(slashIdx + 1) : token;
    const dirNode = this.getNode(normalizePath(this.cwd, dirPart || '.'));
    if (!dirNode || dirNode.type !== 'dir' || !dirNode.children) return;
    const matches = Object.keys(dirNode.children).filter((name) => name.startsWith(prefix));
    if (matches.length === 1) {
      const entry = matches[0];
      const suffix = dirNode.children[entry].type === 'dir' ? '/' : ' ';
      const rest = entry.slice(prefix.length) + suffix;
      this.line = before + rest + this.line.slice(this.cursor);
      this.cursor += rest.length;
      this.redrawLine();
    } else if (matches.length > 1) {
      this.cb.write('\r\n' + matches.join('  ') + '\r\n');
      this.redrawLine();
    }
  }

  private exitOrLeaveSession(code: number): void {
    if (this.session.kind !== 'local') {
      const prev =
        this.session.kind === 'ssh' ? `Connection to ${this.getHost()} closed.` : 'logout';
      this.session = { kind: 'local' };
      this.cb.onSessionChange(this.session);
      this.cb.onTitleChange(this.title());
      this.cb.write(`${prev}\r\n`);
      return;
    }
    this.exited = true;
    this.cb.onExit(code);
  }

  private async executeLine(raw: string): Promise<boolean> {
    const trimmed = raw.trim();
    if (!trimmed) return false;

    const seqParts = trimmed.split(/\s*;\s*/).filter(Boolean);
    for (const seq of seqParts) {
      const andParts = seq.split(/\s*&&\s*/).filter(Boolean);
      for (const part of andParts) {
        const res = await this.executePipeline(part);
        if (res.async || this.exited) return res.async;
        if (!res.ok) break;
      }
    }
    return false;
  }

  private async executePipeline(segment: string): Promise<{ ok: boolean; async: boolean }> {
    let redirMode: 'write' | 'append' | null = null;
    let redirTarget: string | null = null;
    let cmdPart = segment;

    const appendMatch = segment.match(/^(.*?)>>\s*(\S+)\s*$/);
    const writeMatch = !appendMatch ? segment.match(/^(.*?)>\s*(\S+)\s*$/) : null;
    if (appendMatch) {
      cmdPart = appendMatch[1].trim();
      redirTarget = appendMatch[2];
      redirMode = 'append';
    } else if (writeMatch) {
      cmdPart = writeMatch[1].trim();
      redirTarget = writeMatch[2];
      redirMode = 'write';
    }

    const stages = cmdPart
      .split('|')
      .map((s) => s.trim())
      .filter(Boolean);
    let stdin = '';
    let lastOk = true;
    for (let i = 0; i < stages.length; i++) {
      const isLast = i === stages.length - 1;
      const result = await this.runSingleCommand(stages[i], stdin);
      lastOk = result.ok ?? true;
      if (result.async) return { ok: true, async: true };
      if (isLast) {
        if (redirTarget && redirMode) {
          this.writeFile(redirTarget, result.out, redirMode === 'append');
        } else if (result.out) {
          this.cb.write(result.out.replace(/\r?\n/g, '\r\n'));
          if (!result.out.endsWith('\n')) this.cb.write('\r\n');
        }
      } else {
        stdin = result.out;
      }
      if (this.exited) return { ok: true, async: false };
    }
    return { ok: lastOk, async: false };
  }

  private writeFile(path: string, content: string, append: boolean): void {
    const info = this.getParent(path);
    if (!info || !info.parent.children) {
      this.cb.write(`bash: ${path}: No such file or directory\r\n`);
      return;
    }
    const existing = info.parent.children[info.name];
    if (existing?.type === 'dir') {
      this.cb.write(`bash: ${path}: Is a directory\r\n`);
      return;
    }
    const text = content.endsWith('\n') ? content : `${content}\n`;
    info.parent.children[info.name] = {
      type: 'file',
      content: append ? (existing?.content ?? '') + text : text,
    };
  }

  private async runSingleCommand(
    stage: string,
    stdin: string,
  ): Promise<{ out: string; ok?: boolean; async?: boolean }> {
    const expanded = stage.replace(/\$([A-Za-z_][A-Za-z0-9_]*)/g, (_, name) => {
      if (name === 'PWD') return this.cwd;
      if (name === 'USER') return this.getUser();
      if (name === 'HOSTNAME') return this.getHost();
      return this.env[name] ?? '';
    });
    let tokens = splitTokens(expanded);
    if (tokens.length === 0) return { out: '' };

    // Expand aliases
    if (this.aliases[tokens[0]]) {
      tokens = [...splitTokens(this.aliases[tokens[0]]), ...tokens.slice(1)];
    }

    const [cmd, ...args] = tokens;

    switch (cmd) {
      case 'help':
        return {
          out:
            '\x1b[1;32mNexterm shell — commandes disponibles:\x1b[0m\n' +
            '  Fichiers:   ls, cd, pwd, cat, touch, mkdir, rm, cp, mv, find, tree, head, tail, wc\n' +
            '  Texte:      echo, grep, sort, uniq, seq, history, alias\n' +
            '  Dev tools:  json, jwt, base64, sha256, uuid, hex, url, timestamp, git, curl\n' +
            '  Système:    whoami, id, hostname, uname, date, env, export, which, ps, free, df\n' +
            '  Réseau:     ip, ss, ping\n' +
            '  Sécurité:   sudo -i, su, ssh user@host, sleep <secs>, colors, neofetch\n' +
            '  Session:    clear, exit\n',
        };

      case 'clear':
      case 'reset':
        this.cb.clear();
        return { out: '' };

      case 'pwd':
        return { out: `${this.cwd}\n` };

      case 'whoami':
        return { out: `${this.getUser()}\n` };

      case 'which':
        if (!args[0]) return { out: '', ok: false };
        return KNOWN_COMMANDS.includes(args[0])
          ? { out: `/usr/bin/${args[0]}\n` }
          : { out: `which: no ${args[0]} in PATH\n`, ok: false };

      case 'alias':
        if (args.length === 0) {
          return {
            out:
              Object.entries(this.aliases)
                .map(([k, v]) => `alias ${k}='${v}'`)
                .join('\n') + '\n',
          };
        }
        for (const a of args) {
          const eq = a.indexOf('=');
          if (eq > 0) this.aliases[a.slice(0, eq)] = a.slice(eq + 1);
        }
        return { out: '' };

      case 'id':
        return {
          out:
            this.session.kind === 'root'
              ? 'uid=0(root) gid=0(root) groups=0(root)\n'
              : `uid=1000(${USER}) gid=1000(${USER}) groups=1000(${USER}),27(sudo)\n`,
        };

      case 'hostname':
        return { out: `${this.getHost()}\n` };

      case 'uname':
        return {
          out: args.includes('-a')
            ? `Linux ${HOST} 6.12.0-nexterm #1 SMP x86_64 GNU/Linux\n`
            : 'Linux\n',
        };

      case 'date':
        return { out: `${new Date().toString()}\n` };

      case 'timestamp': {
        if (!args[0]) {
          const now = Date.now();
          return {
            out: `Unix (s):  ${Math.floor(now / 1000)}\nUnix (ms): ${now}\nISO 8601:  ${new Date(now).toISOString()}\n`,
          };
        }
        const n = Number(args[0]);
        if (!Number.isNaN(n)) {
          const ms = n < 1e12 ? n * 1000 : n;
          return { out: `${new Date(ms).toISOString()}\n` };
        }
        const parsed = Date.parse(args.join(' '));
        if (Number.isNaN(parsed)) return { out: 'timestamp: invalid date\n', ok: false };
        return { out: `${Math.floor(parsed / 1000)}\n` };
      }

      case 'uuid':
        return {
          out: `${crypto.randomUUID?.() ?? '00000000-0000-4000-8000-000000000000'}\n`,
        };

      case 'sha256': {
        const input = args.length > 0 ? args.join(' ') : stdin.replace(/\n$/, '');
        try {
          const data = new TextEncoder().encode(input);
          const hashBuf = await crypto.subtle.digest('SHA-256', data);
          const hex = Array.from(new Uint8Array(hashBuf))
            .map((b) => b.toString(16).padStart(2, '0'))
            .join('');
          return { out: `${hex}\n` };
        } catch {
          return { out: 'sha256: Web Crypto API unavailable\n', ok: false };
        }
      }

      case 'base64': {
        const isDecode = args[0] === '-d' || args[0] === 'dec' || args[0] === 'decode';
        const rest = isDecode || args[0] === 'enc' || args[0] === 'encode' ? args.slice(1) : args;
        const input = rest.length > 0 ? rest.join(' ') : stdin.replace(/\n$/, '');
        try {
          if (isDecode) {
            return { out: `${decodeURIComponent(escape(atob(input.trim())))}\n` };
          }
          return { out: `${btoa(unescape(encodeURIComponent(input)))}\n` };
        } catch {
          return { out: 'base64: invalid input\n', ok: false };
        }
      }

      case 'hex': {
        const isDecode = args[0] === '-d' || args[0] === 'dec';
        const input = (isDecode ? args.slice(1) : args).join(' ') || stdin.replace(/\n$/, '');
        if (isDecode) {
          const clean = input.replace(/\s+/g, '');
          let text = '';
          for (let i = 0; i < clean.length; i += 2) {
            text += String.fromCharCode(parseInt(clean.slice(i, i + 2), 16));
          }
          return { out: `${text}\n` };
        }
        return {
          out:
            Array.from(new TextEncoder().encode(input))
              .map((b) => b.toString(16).padStart(2, '0'))
              .join(' ') + '\n',
        };
      }

      case 'url': {
        const isDecode = args[0] === '-d' || args[0] === 'dec';
        const input = (isDecode ? args.slice(1) : args).join(' ') || stdin.replace(/\n$/, '');
        try {
          return {
            out: `${isDecode ? decodeURIComponent(input) : encodeURIComponent(input)}\n`,
          };
        } catch {
          return { out: 'url: malformed URI\n', ok: false };
        }
      }

      case 'json': {
        const rawArg = args.join(' ') || stdin;
        let text = rawArg;
        if (args.length === 1 && !args[0].trim().startsWith('{') && !args[0].trim().startsWith('[')) {
          const node = this.getNode(normalizePath(this.cwd, args[0]));
          if (node?.type === 'file' && node.content) text = node.content;
        }
        try {
          const parsed = JSON.parse(text);
          return { out: `${JSON.stringify(parsed, null, 2)}\n` };
        } catch (err) {
          return { out: `\x1b[31mjson: ${String(err)}\x1b[0m\n`, ok: false };
        }
      }

      case 'jwt': {
        const token = (args[0] ?? stdin).trim();
        const parts = token.split('.');
        if (parts.length < 2) {
          return { out: 'Usage: jwt <header.payload.signature>\n', ok: false };
        }
        try {
          const b64 = (s: string) => {
            const pad = s.replace(/-/g, '+').replace(/_/g, '/');
            return JSON.parse(atob(pad + '='.repeat((4 - (pad.length % 4)) % 4)));
          };
          const header = b64(parts[0]);
          const payload = b64(parts[1]);
          return {
            out:
              `\x1b[1;36mHeader:\x1b[0m\n${JSON.stringify(header, null, 2)}\n` +
              `\x1b[1;32mPayload:\x1b[0m\n${JSON.stringify(payload, null, 2)}\n`,
          };
        } catch {
          return { out: 'jwt: unable to decode token\n', ok: false };
        }
      }

      case 'env':
        return {
          out:
            Object.entries(this.env)
              .map(([k, v]) => `${k}=${v}`)
              .join('\n') + '\n',
        };

      case 'export':
        for (const arg of args) {
          const eq = arg.indexOf('=');
          if (eq > 0) this.env[arg.slice(0, eq)] = arg.slice(eq + 1);
        }
        return { out: '' };

      case 'history':
        return {
          out:
            this.history
              .map((h, i) => `  ${String(i + 1).padStart(3)}  ${h}`)
              .join('\n') + '\n',
        };

      case 'seq': {
        const start = args.length >= 2 ? Number(args[0]) : 1;
        const end = Math.min(start + 200, Number(args.length >= 2 ? args[1] : args[0]) || 1);
        const out: number[] = [];
        for (let i = start; i <= end; i++) out.push(i);
        return { out: out.join('\n') + '\n' };
      }

      case 'sort': {
        const lines = stdin.split('\n').filter(Boolean);
        lines.sort();
        if (args.includes('-r')) lines.reverse();
        return { out: lines.join('\n') + (lines.length ? '\n' : '') };
      }

      case 'uniq': {
        const lines = stdin.split('\n').filter(Boolean);
        return { out: Array.from(new Set(lines)).join('\n') + (lines.length ? '\n' : '') };
      }

      case 'echo':
        return { out: `${args.join(' ')}\n` };

      case 'cd': {
        const dest = normalizePath(this.cwd, args[0] ?? HOME_DIR);
        const node = this.getNode(dest);
        if (!node) return { out: `bash: cd: ${args[0]}: No such file or directory\n`, ok: false };
        if (node.type !== 'dir') return { out: `bash: cd: ${args[0]}: Not a directory\n`, ok: false };
        this.cwd = dest;
        this.env.PWD = dest;
        this.cb.onCwdChange(dest);
        this.cb.onTitleChange(this.title());
        return { out: '' };
      }

      case 'ls': {
        const showAll = args.some((a) => a.startsWith('-') && a.includes('a'));
        const longFmt = args.some((a) => a.startsWith('-') && a.includes('l'));
        const target = args.find((a) => !a.startsWith('-')) ?? '.';
        const full = normalizePath(this.cwd, target);
        const node = this.getNode(full);
        if (!node) {
          return { out: `ls: cannot access '${target}': No such file or directory\n`, ok: false };
        }
        if (node.type === 'file') return { out: `${target}\n` };
        const entries = Object.keys(node.children ?? {})
          .filter((n) => showAll || !n.startsWith('.'))
          .sort();
        if (longFmt) {
          const lines = entries.map((name) => {
            const child = node.children![name];
            const perms = child.type === 'dir' ? 'drwxr-xr-x' : '-rw-r--r--';
            const size = String(child.content?.length ?? 4096).padStart(5);
            const colored = child.type === 'dir' ? `\x1b[1;34m${name}\x1b[0m` : name;
            return `${perms} 1 ${this.getUser()} ${this.getUser()} ${size} Dec 29 08:47 ${colored}`;
          });
          return { out: lines.join('\n') + (lines.length ? '\n' : '') };
        }
        const colored = entries.map((name) =>
          node.children![name].type === 'dir' ? `\x1b[1;34m${name}\x1b[0m` : name,
        );
        return { out: colored.join('  ') + (colored.length ? '\n' : '') };
      }

      case 'cat': {
        if (args.length === 0) return { out: stdin };
        const chunks: string[] = [];
        for (const p of args) {
          const node = this.getNode(normalizePath(this.cwd, p));
          if (!node) chunks.push(`cat: ${p}: No such file or directory\n`);
          else if (node.type === 'dir') chunks.push(`cat: ${p}: Is a directory\n`);
          else chunks.push(node.content ?? '');
        }
        return { out: chunks.join('') };
      }

      case 'touch':
        for (const p of args) {
          const info = this.getParent(p);
          if (info?.parent.children && !info.parent.children[info.name]) {
            info.parent.children[info.name] = { type: 'file', content: '' };
          }
        }
        return { out: '' };

      case 'mkdir':
        for (const p of args.filter((a) => !a.startsWith('-'))) {
          const info = this.getParent(p);
          if (info?.parent.children && !info.parent.children[info.name]) {
            info.parent.children[info.name] = { type: 'dir', children: {} };
          }
        }
        return { out: '' };

      case 'rm': {
        const recursive = args.some((a) => a.startsWith('-') && (a.includes('r') || a.includes('R')));
        const paths = args.filter((a) => !a.startsWith('-'));
        const errs: string[] = [];
        for (const p of paths) {
          const info = this.getParent(p);
          const target = info?.parent.children?.[info.name];
          if (!info || !target) errs.push(`rm: cannot remove '${p}': No such file or directory\n`);
          else if (target.type === 'dir' && !recursive) errs.push(`rm: cannot remove '${p}': Is a directory\n`);
          else delete info.parent.children![info.name];
        }
        return { out: errs.join(''), ok: errs.length === 0 };
      }

      case 'cp':
      case 'mv': {
        if (args.length < 2) return { out: `${cmd}: missing file operand\n`, ok: false };
        const [srcPath, dstPath] = args;
        const srcInfo = this.getParent(srcPath);
        const srcNode = srcInfo?.parent.children?.[srcInfo.name];
        if (!srcInfo || !srcNode) {
          return { out: `${cmd}: cannot stat '${srcPath}': No such file or directory\n`, ok: false };
        }
        const dstInfo = this.getParent(dstPath);
        if (!dstInfo?.parent.children) {
          return { out: `${cmd}: cannot create '${dstPath}': No such directory\n`, ok: false };
        }
        dstInfo.parent.children[dstInfo.name] = JSON.parse(JSON.stringify(srcNode));
        if (cmd === 'mv') delete srcInfo.parent.children![srcInfo.name];
        return { out: '' };
      }

      case 'grep': {
        const ignoreCase = args.some((a) => a.startsWith('-') && a.includes('i'));
        const rest = args.filter((a) => !a.startsWith('-'));
        const pat = rest[0] ?? '';
        const source = rest[1]
          ? this.getNode(normalizePath(this.cwd, rest[1]))?.content ?? ''
          : stdin;
        const needle = ignoreCase ? pat.toLowerCase() : pat;
        const lines = source.split('\n').filter((line) => {
          const hay = ignoreCase ? line.toLowerCase() : line;
          return hay.includes(needle);
        });
        return { out: lines.join('\n') + (lines.length ? '\n' : ''), ok: lines.length > 0 };
      }

      case 'head': {
        const file = args.find((a) => !a.startsWith('-'));
        const source = file
          ? this.getNode(normalizePath(this.cwd, file))?.content ?? ''
          : stdin;
        return { out: source.split('\n').slice(0, 10).join('\n') + '\n' };
      }

      case 'tail': {
        const file = args.find((a) => !a.startsWith('-'));
        const source = file
          ? this.getNode(normalizePath(this.cwd, file))?.content ?? ''
          : stdin;
        return { out: source.split('\n').slice(-10).join('\n') + '\n' };
      }

      case 'wc': {
        const file = args.find((a) => !a.startsWith('-'));
        const source = file
          ? this.getNode(normalizePath(this.cwd, file))?.content ?? ''
          : stdin;
        const lines = source ? source.split('\n').length : 0;
        const words = source.trim() ? source.trim().split(/\s+/).length : 0;
        return { out: `  ${lines}  ${words}  ${source.length}${file ? ` ${file}` : ''}\n` };
      }

      case 'find': {
        const rootPath = normalizePath(this.cwd, args[0] ?? '.');
        const rootNode = this.getNode(rootPath);
        if (!rootNode) return { out: `find: '${args[0]}': No such file or directory\n`, ok: false };
        const out: string[] = [];
        const walk = (n: FsNode, p: string) => {
          out.push(p);
          if (n.type === 'dir' && n.children) {
            for (const [k, v] of Object.entries(n.children)) {
              walk(v, `${p === '/' ? '' : p}/${k}`);
            }
          }
        };
        walk(rootNode, rootPath);
        return { out: out.join('\n') + '\n' };
      }

      case 'tree': {
        const rootPath = normalizePath(this.cwd, args[0] ?? '.');
        const rootNode = this.getNode(rootPath);
        if (!rootNode || rootNode.type !== 'dir') {
          return { out: `${args[0] ?? '.'} [error opening dir]\n`, ok: false };
        }
        const out: string[] = [rootPath];
        const walk = (n: FsNode, prefix: string) => {
          const keys = Object.keys(n.children ?? {}).sort();
          keys.forEach((k, idx) => {
            const last = idx === keys.length - 1;
            const child = n.children![k];
            out.push(
              `${prefix}${last ? '└── ' : '├── '}${
                child.type === 'dir' ? `\x1b[1;34m${k}\x1b[0m` : k
              }`,
            );
            if (child.type === 'dir') walk(child, prefix + (last ? '    ' : '│   '));
          });
        };
        walk(rootNode, '');
        return { out: out.join('\n') + '\n' };
      }

      case 'git': {
        const sub = args[0] ?? 'status';
        if (sub === 'status') {
          return {
            out:
              'On branch \x1b[1;32mmain\x1b[0m\nYour branch is up to date with \'origin/main\'.\n\nnothing to commit, working tree clean\n',
          };
        }
        if (sub === 'branch') {
          return { out: '* \x1b[1;32mmain\x1b[0m\n  feat/pwa-install\n' };
        }
        if (sub === 'log') {
          return {
            out:
              '\x1b[33ma7f91c2\x1b[0m (HEAD -> main) Add PWA offline install & split panes\n' +
              '\x1b[33m4b208e1\x1b[0m Add developer utilities to sandbox shell\n' +
              '\x1b[33m91d4a07\x1b[0m Enhance Paste Guard with secret leak detection\n' +
              '\x1b[33m0c3e71b\x1b[0m Migrate Nexterm to React + xterm.js\n',
          };
        }
        return { out: `git: simulated subcommand "${sub}"\n` };
      }

      case 'ps':
        return {
          out:
            '  PID TTY      TIME     CMD\n' +
            `    1 pts/0    00:00:00 ${this.shellPath}\n` +
            '   42 pts/0    00:00:01 nexterm-web\n' +
            (this.runningCmd ? `   99 pts/0    00:00:00 ${this.runningCmd}\n` : ''),
        };

      case 'free':
        return {
          out:
            '               total        used        free      available\n' +
            'Mem:         sandbox       local       ready        online\n',
        };

      case 'df':
        return {
          out:
            'Filesystem      Type     Mounted on\n' +
            'memory-fs       virtual  /\n' +
            'localStorage    browser  ~/.config/nexterm\n',
        };

      case 'ip': {
        const { interfaces } = getNetworkSnapshot();
        return {
          out:
            interfaces
              .map(
                (i) =>
                  `${i.name}: <${i.up ? 'UP,LOWER_UP' : 'DOWN'}> ${
                    i.loopback ? 'LOOPBACK' : 'BROADCAST'
                  }\n` + i.addresses.map((a) => `    inet ${a}`).join('\n'),
              )
              .join('\n') + '\n',
        };
      }

      case 'ss': {
        const { sockets } = getNetworkSnapshot();
        return {
          out:
            'Proto  Local Address:Port   Process\n' +
            sockets
              .map(
                (s) =>
                  `${s.protocol.padEnd(6)} ${(s.address + ':' + s.port).padEnd(20)} ${
                    s.process ?? 'other user'
                  }`,
              )
              .join('\n') +
            '\n',
        };
      }

      case 'ping': {
        const target = args[0] ?? '127.0.0.1';
        return {
          out:
            `PING ${target}: browser sandbox (ICMP unavailable)\n` +
            `Online state: ${navigator.onLine ? 'online' : 'offline'}\n`,
        };
      }

      case 'curl': {
        const url = args.find((a) => !a.startsWith('-'));
        if (!url) return { out: 'curl: try \'curl https://example.com\'\n', ok: false };
        return {
          out: `HTTP/2 (simulated preview) — target: ${url}\nNote: browser CORS restricts arbitrary outbound curl requests.\n`,
        };
      }

      case 'colors': {
        const row1 = Array.from({ length: 8 }, (_, i) => `\x1b[4${i}m   \x1b[0m`).join('');
        const row2 = Array.from({ length: 8 }, (_, i) => `\x1b[10${i}m   \x1b[0m`).join('');
        return { out: `Standard: ${row1}\nBright:   ${row2}\n` };
      }

      case 'neofetch':
        return {
          out:
            `\x1b[38;5;48m   _   __          __                   \x1b[0m  ${this.getUser()}@${this.getHost()}\n` +
            `\x1b[38;5;48m  / | / /__  _  __/ /____  _________ ___ \x1b[0m  ----------------\n` +
            `\x1b[38;5;48m /  |/ / _ \\| |/_/ __/ _ \\/ ___/ __ \`__ \\\x1b[0m  OS: Nexterm Web (PWA)\n` +
            `\x1b[38;5;48m/ /|  /  __/>  </ /_/  __/ /  / / / / / /\x1b[0m  Shell: ${this.shellPath}\n` +
            `\x1b[38;5;48m/_/ |_/\\___/_/|_|\\__/\\___/_/  /_/ /_/ /_/\x1b[0m  Terminal: xterm.js\n`,
        };

      case 'sudo': {
        if (args[0] === '-i' || args[0] === '-s' || args[0] === 'su') {
          this.session = { kind: 'root' };
          this.cb.onSessionChange(this.session);
          this.cb.onTitleChange(this.title());
          return {
            out: '\x1b[33m[nexterm] Session root simulée active — tapez "exit" pour revenir.\x1b[0m\n',
          };
        }
        return { out: `sudo: executing "${args.join(' ')}" (sandboxed)\n` };
      }

      case 'su':
        this.session = { kind: 'root' };
        this.cb.onSessionChange(this.session);
        this.cb.onTitleChange(this.title());
        return {
          out: '\x1b[33m[nexterm] Session root simulée active — tapez "exit" pour revenir.\x1b[0m\n',
        };

      case 'ssh': {
        const dest = parseSshDestination([cmd, ...args]);
        this.session = { kind: 'ssh', target: dest };
        this.cb.onSessionChange(this.session);
        this.cb.onTitleChange(this.title());
        return {
          out: `\x1b[33m[nexterm] Session SSH simulée${
            dest ? ` → ${dest}` : ''
          } — tapez "exit" pour quitter.\x1b[0m\n`,
        };
      }

      case 'sleep': {
        const secs = Math.min(60, Math.max(1, Number(args[0]) || 3));
        this.runningCmd = `sleep ${secs}`;
        this.cb.onRunningChange(this.runningCmd);
        this.cb.onTitleChange(`sleep ${secs}`);
        this.runningTimer = window.setTimeout(() => {
          this.runningTimer = null;
          this.runningCmd = null;
          this.cb.onRunningChange(null);
          this.cb.onTitleChange(this.title());
          if (!this.exited) this.prompt();
        }, secs * 1000);
        return { out: '', async: true };
      }

      case 'exit':
      case 'logout':
        this.exitOrLeaveSession(Number(args[0]) || 0);
        return { out: '' };

      default:
        return { out: `bash: ${cmd}: command not found (try 'help')\n`, ok: false };
    }
  }
}
