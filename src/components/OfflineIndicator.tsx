import { WifiOff } from 'lucide-react';
import { useOnlineStatus } from '../hooks/useOnlineStatus';

export function OfflineIndicator({ label = 'Mode hors ligne — cache local actif' }: { label?: string }) {
  const isOnline = useOnlineStatus();
  if (isOnline) return null;

  return (
    <div className="offline-toast" role="status" aria-live="polite">
      <WifiOff size={13} />
      <span>{label}</span>
    </div>
  );
}
