export const VPN_PREFIXES = ['tun', 'tap', 'wg', 'ppp', 'tailscale', 'proton', 'nordlynx'];
export const VIRTUAL_PREFIXES = ['docker', 'veth', 'br-', 'virbr'];

export interface NetworkInterface {
  name: string;
  up: boolean;
  loopback: boolean;
  addresses: string[];
}

export interface ListeningSocket {
  protocol: 'tcp' | 'tcp6' | 'udp' | 'udp6';
  address: string;
  port: number;
  process?: string;
}

export function isVpnInterface(iface: NetworkInterface): boolean {
  return VPN_PREFIXES.some((prefix) => iface.name.startsWith(prefix));
}

export function isSocketExposed(socket: ListeningSocket): boolean {
  return socket.address !== '127.0.0.1' && socket.address !== '::1';
}

export function localAddress(interfaces: NetworkInterface[]): string | null {
  const candidates = interfaces
    .filter((i) => i.up && !i.loopback)
    .filter((i) => !VIRTUAL_PREFIXES.some((p) => i.name.startsWith(p)))
    .sort((a, b) => Number(isVpnInterface(a)) - Number(isVpnInterface(b)));

  for (const iface of candidates) {
    const ipv4 = iface.addresses.find((addr) => /^\d+\.\d+\.\d+\.\d+$/.test(addr));
    if (ipv4) return ipv4;
  }
  return null;
}

export function activeVpn(interfaces: NetworkInterface[]): string | null {
  const vpn = interfaces.find((i) => i.up && isVpnInterface(i));
  return vpn ? vpn.name : null;
}

/**
 * Browser sandboxes cannot inspect kernel sockets or network interfaces.
 * Returns a clearly labeled simulated snapshot reflecting current online state.
 */
export function getNetworkSnapshot(): {
  interfaces: NetworkInterface[];
  sockets: ListeningSocket[];
} {
  const online = typeof navigator !== 'undefined' ? navigator.onLine : true;
  const interfaces: NetworkInterface[] = [
    {
      name: 'lo',
      up: true,
      loopback: true,
      addresses: ['127.0.0.1', '::1'],
    },
    {
      name: 'eth0',
      up: online,
      loopback: false,
      addresses: online ? ['192.168.1.42', 'fe80::215:5dff:fe01:4a2b'] : [],
    },
    {
      name: 'wg0',
      up: false,
      loopback: false,
      addresses: ['10.8.0.2'],
    },
  ];

  const port =
    typeof window !== 'undefined' && window.location.port
      ? Number(window.location.port)
      : typeof window !== 'undefined' && window.location.protocol === 'https:'
        ? 443
        : 3000;

  const sockets: ListeningSocket[] = [
    {
      protocol: 'tcp',
      address: '127.0.0.1',
      port,
      process: 'nexterm-web',
    },
    {
      protocol: 'tcp',
      address: '0.0.0.0',
      port: 22,
      process: undefined,
    },
    {
      protocol: 'udp',
      address: '127.0.0.1',
      port: 53,
      process: undefined,
    },
  ];

  sockets.sort((a, b) => {
    const expDiff = Number(!isSocketExposed(a)) - Number(!isSocketExposed(b));
    if (expDiff !== 0) return expDiff;
    if (a.port !== b.port) return a.port - b.port;
    return a.protocol.localeCompare(b.protocol);
  });

  return { interfaces, sockets };
}

export function shortenHome(path: string, home = '/home/analyst'): string {
  if (path === home) return '~';
  if (path.startsWith(`${home}/`)) return `~/${path.slice(home.length + 1)}`;
  return path;
}
