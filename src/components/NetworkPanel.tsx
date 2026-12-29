import { RefreshCw, X } from 'lucide-react';
import {
  getNetworkSnapshot,
  isSocketExposed,
  isVpnInterface,
  type ListeningSocket,
  type NetworkInterface,
} from '../security/network';
import { useState } from 'react';

interface NetworkPanelProps {
  onClose: () => void;
}

export function NetworkPanel({ onClose }: NetworkPanelProps) {
  const [snapshot, setSnapshot] = useState<{
    interfaces: NetworkInterface[];
    sockets: ListeningSocket[];
  }>(() => getNetworkSnapshot());

  const refresh = () => setSnapshot(getNetworkSnapshot());

  return (
    <aside className="network-panel" aria-label="Local network panel">
      <div className="network-panel-header">
        <span className="section" style={{ flex: 1, marginTop: 0 }}>
          LOCAL NETWORK
        </span>
        <button type="button" className="flat" title="Refresh" onClick={refresh}>
          <RefreshCw size={13} />
        </button>
        <button type="button" className="flat" title="Close panel" onClick={onClose}>
          <X size={14} />
        </button>
      </div>

      <div className="network-panel-scroll">
        <div className="section">INTERFACES</div>
        {snapshot.interfaces.map((iface) => {
          const state = iface.up ? 'up' : 'down';
          const kind = isVpnInterface(iface) ? ' · vpn' : '';
          return (
            <div key={iface.name} style={{ marginBottom: 4 }}>
              <div className="mono">{`${iface.name} [${state}${kind}]`}</div>
              {iface.addresses.map((addr) => (
                <div key={addr} className="hint" style={{ paddingLeft: 10 }}>
                  {addr}
                </div>
              ))}
            </div>
          );
        })}

        <div className="section" style={{ marginTop: 8 }}>
          LISTENING PORTS
        </div>
        {snapshot.sockets.length === 0 ? (
          <div className="hint">none</div>
        ) : (
          snapshot.sockets.map((socket) => {
            const owner = socket.process ?? 'other user';
            const exposed = isSocketExposed(socket);
            return (
              <div key={`${socket.protocol}-${socket.address}-${socket.port}`} style={{ marginBottom: 3 }}>
                <div className={exposed ? 'warning' : 'mono'}>
                  {`${socket.protocol.padEnd(4)} ${String(socket.port).padStart(5)}  ${owner}`}
                </div>
                <div className="hint" style={{ paddingLeft: 10 }}>
                  {socket.address}
                </div>
              </div>
            );
          })
        )}

        <div className="hint" style={{ marginTop: 8 }}>
          Orange: not limited to this machine (a firewall may still block it). Browser sandbox:
          shows simulated local interface and port data because kernel sockets are unavailable in
          the web runtime.
        </div>
      </div>
    </aside>
  );
}
