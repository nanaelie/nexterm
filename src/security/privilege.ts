export type SessionState =
  | { kind: 'local' }
  | { kind: 'root' }
  | { kind: 'ssh'; target?: string };

export function sessionBadge(session: SessionState): string | null {
  switch (session.kind) {
    case 'local':
      return null;
    case 'root':
      return 'ROOT';
    case 'ssh':
      return session.target ? `SSH → ${session.target}` : 'SSH';
  }
}

export function sessionShortBadge(session: SessionState): string | null {
  switch (session.kind) {
    case 'local':
      return null;
    case 'root':
      return 'ROOT';
    case 'ssh':
      return 'SSH';
  }
}

export function sessionAlertClass(session: SessionState): string {
  switch (session.kind) {
    case 'local':
      return '';
    case 'root':
      return 'alert-root';
    case 'ssh':
      return 'alert-ssh';
  }
}

const SSH_OPTIONS_WITH_VALUE = 'BbcDEeFIiJLlmOoPpQRSWw';

export function parseSshDestination(args: string[]): string | undefined {
  for (let i = 1; i < args.length; i++) {
    const arg = args[i];
    if (!arg.startsWith('-')) {
      return arg.replace(/[\x00-\x1f\x7f]/g, '');
    }
    const flags = arg.slice(1);
    const valPos = flags.split('').findIndex((f) => SSH_OPTIONS_WITH_VALUE.includes(f));
    if (valPos !== -1 && valPos + 1 === flags.length) {
      i++;
    }
  }
  return undefined;
}
