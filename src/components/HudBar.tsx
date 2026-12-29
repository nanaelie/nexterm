import {
  activeVpn,
  localAddress,
  shortenHome,
  type NetworkInterface,
} from '../security/network';
import { sessionAlertClass, sessionBadge, type SessionState } from '../security/privilege';

interface HudBarProps {
  session: SessionState;
  cwd: string;
  processName: string | null;
  interfaces: NetworkInterface[];
  networkEnabled: boolean;
  onToggleNetwork: () => void;
}

export function HudBar({
  session,
  cwd,
  processName,
  interfaces,
  networkEnabled,
  onToggleNetwork,
}: HudBarProps) {
  const badge = sessionBadge(session);
  const alertClass = sessionAlertClass(session);
  const address = localAddress(interfaces) ?? 'offline';
  const vpn = activeVpn(interfaces);
  const user = session.kind === 'root' ? 'root' : 'analyst';

  return (
    <div className="hud">
      {badge && <span className={`badge hud-item ${alertClass}`}>{badge}</span>}
      <span className="hud-item">{`${user}@nexterm-web`}</span>
      <span className="hud-dir" title={cwd}>
        <span>{shortenHome(cwd)}</span>
      </span>
      <span className="hud-proc">{`PROC ${processName ?? 'idle'}`}</span>
      <span className="hud-item">{`IP ${address}`}</span>
      <span className={`hud-item ${vpn ? 'secure' : ''}`}>
        {vpn ? `VPN ${vpn}` : 'VPN off'}
      </span>
      <button
        type="button"
        className="flat"
        title="Local network panel"
        disabled={!networkEnabled}
        onClick={onToggleNetwork}
      >
        NET
      </button>
    </div>
  );
}
