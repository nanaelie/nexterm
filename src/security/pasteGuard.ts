function isInvisible(ch: string): boolean {
  const code = ch.codePointAt(0) ?? 0;
  return (
    (code >= 0x200b && code <= 0x200f) ||
    (code >= 0x202a && code <= 0x202e) ||
    (code >= 0x2060 && code <= 0x2069) ||
    code === 0xfeff
  );
}

function isControl(ch: string): boolean {
  const code = ch.codePointAt(0) ?? 0;
  return (code >= 0 && code <= 0x1f) || (code >= 0x7f && code <= 0x9f);
}

const INTERPRETERS = new Set(['sh', 'bash', 'zsh', 'fish', 'python', 'python3', 'perl', 'node']);

function pipesDownloadToInterpreter(line: string): boolean {
  const curlIdx = line.indexOf('curl ');
  const wgetIdx = line.indexOf('wget ');
  const start =
    curlIdx !== -1 && wgetIdx !== -1
      ? Math.min(curlIdx, wgetIdx)
      : curlIdx !== -1
        ? curlIdx
        : wgetIdx;
  if (start === -1) return false;
  return line
    .slice(start)
    .split('|')
    .slice(1)
    .some((stage) => {
      const words = stage.trim().split(/\s+/).filter(Boolean);
      let i = 0;
      while (words[i] === 'sudo') i++;
      const word = words[i];
      if (!word) return false;
      const program = word.split('/').pop() ?? word;
      return INTERPRETERS.has(program);
    });
}

function removesRecursivelyAndForcefully(line: string): boolean {
  return line.split(/[;&|]/).some((command) => {
    const words = command.trim().split(/\s+/).filter(Boolean);
    let i = 0;
    while (words[i] === 'sudo') i++;
    if (words[i] !== 'rm') return false;
    let recursive = false;
    let force = false;
    for (let j = i + 1; j < words.length; j++) {
      const word = words[j];
      if (word === '--recursive') recursive = true;
      else if (word === '--force') force = true;
      else if (word.startsWith('-') && !word.startsWith('--')) {
        const flags = word.slice(1);
        if (flags.includes('r') || flags.includes('R')) recursive = true;
        if (flags.includes('f')) force = true;
      }
    }
    return recursive && force;
  });
}

const SECRET_PATTERNS: { pattern: RegExp; label: string }[] = [
  { pattern: /-----BEGIN (?:RSA |EC |OPENSSH |DSA )?PRIVATE KEY-----/, label: 'Private cryptographic key detected' },
  { pattern: /\bAKIA[0-9A-Z]{16}\b/, label: 'Possible AWS access key detected' },
  { pattern: /\b(?:ghp|gho|ghu|ghs|ghr)_[A-Za-z0-9]{20,}\b/, label: 'Possible GitHub token detected' },
  { pattern: /\bsk-[A-Za-z0-9_-]{24,}\b/, label: 'Possible API secret key detected' },
  { pattern: /\bAIza[0-9A-Za-z\-_]{35}\b/, label: 'Possible cloud API key detected' },
];

export function analyzePaste(text: string): string[] {
  const risks: string[] = [];
  if (text.includes('\n') || text.includes('\r')) {
    risks.push('Several lines, or a final newline: commands would run immediately');
  }
  const chars = Array.from(text);
  if (chars.some((c) => isControl(c) && c !== '\n' && c !== '\r' && c !== '\t')) {
    risks.push('Hidden control characters');
  }
  if (chars.some(isInvisible)) {
    risks.push('Invisible or text-reordering Unicode characters');
  }
  const lines = text.split(/\r?\n/);
  if (lines.some(pipesDownloadToInterpreter)) {
    risks.push('A download piped straight into an interpreter');
  }
  if (lines.some(removesRecursivelyAndForcefully)) {
    risks.push('Forced recursive deletion (rm -rf)');
  }
  if (text.includes('mkfs') || text.includes('of=/dev/') || text.includes('> /dev/sd')) {
    risks.push('Writes directly to a disk device');
  }
  if (text.replace(/ /g, '').includes(':(){:|:&};:')) {
    risks.push('Fork bomb');
  }
  for (const { pattern, label } of SECRET_PATTERNS) {
    if (pattern.test(text)) {
      risks.push(label);
    }
  }
  return risks;
}

export function previewPaste(text: string): string {
  const MAX_LINES = 8;
  const MAX_WIDTH = 90;
  // Redact middle of potential secrets in the preview so they aren't exposed on screen.
  const redacted = text
    .replace(/\b(AKIA[0-9A-Z]{4})[0-9A-Z]{8}([0-9A-Z]{4})\b/g, '$1••••••••$2')
    .replace(/\b((?:ghp|gho|ghu|ghs|ghr)_[A-Za-z0-9]{4})[A-Za-z0-9]{12,}([A-Za-z0-9]{4})\b/g, '$1••••••••$2')
    .replace(/\b(sk-[A-Za-z0-9_-]{4})[A-Za-z0-9_-]{16,}([A-Za-z0-9_-]{4})\b/g, '$1••••••••$2');

  const lines = redacted.split(/\r?\n/);
  const shown = lines.slice(0, MAX_LINES).map((line) => {
    const chars = Array.from(line);
    let out = '';
    for (const c of chars.slice(0, MAX_WIDTH)) {
      if (c !== '\t' && (isControl(c) || isInvisible(c))) {
        const code = (c.codePointAt(0) ?? 0).toString(16);
        out += `\\u{${code}}`;
      } else {
        out += c;
      }
    }
    if (chars.length > MAX_WIDTH) out += '...';
    return out;
  });
  if (lines.length > MAX_LINES) {
    shown.push(`... ${lines.length - MAX_LINES} more lines`);
  }
  return shown.join('\n');
}
