import { Download, X } from 'lucide-react';
import { useState } from 'react';
import { usePWAInstall } from '../hooks/usePWAInstall';

interface PWAInstallButtonProps {
  label?: string;
  compact?: boolean;
  onFallbackGuide?: () => void;
}

export function PWAInstallButton({
  label = 'Installer',
  compact = false,
}: PWAInstallButtonProps) {
  const { isInstallable, isInstalled, isIOS, install } = usePWAInstall();
  const [showGuide, setShowGuide] = useState(false);

  if (isInstalled) return null;

  const handleClick = () => {
    if (isInstallable) {
      void install();
    } else {
      setShowGuide(true);
    }
  };

  return (
    <>
      <button
        type="button"
        className={compact ? 'flat install-btn-compact' : 'nt-btn install-btn'}
        title={label}
        onClick={handleClick}
      >
        <Download size={compact ? 14 : 13} />
        {!compact && <span>{label}</span>}
      </button>

      {showGuide && (
        <div className="modal-backdrop" onMouseDown={() => setShowGuide(false)}>
          <div
            className="confirm-dialog"
            role="dialog"
            aria-modal="true"
            onMouseDown={(e) => e.stopPropagation()}
          >
            <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between' }}>
              <h2 className="confirm-title">Installer Nexterm</h2>
              <button
                type="button"
                className="flat"
                aria-label="Fermer"
                onClick={() => setShowGuide(false)}
              >
                <X size={15} />
              </button>
            </div>
            {isIOS ? (
              <p className="confirm-detail">
                1. Touchez le bouton <strong>Partager</strong> dans la barre d’outils Safari.
                {'\n'}
                2. Faites défiler et sélectionnez <strong>Sur l’écran d’accueil</strong>.
              </p>
            ) : (
              <p className="confirm-detail">
                Ouvrez Nexterm dans Chrome, Edge ou Brave, puis cliquez sur l’icône d’installation
                dans la barre d’adresse (ou le menu du navigateur → <strong>Installer Nexterm</strong>).
                {'\n\n'}
                L’application fonctionnera hors ligne en fenêtre autonome.
              </p>
            )}
            <div className="confirm-actions">
              <button
                type="button"
                className="confirm-primary"
                onClick={() => setShowGuide(false)}
              >
                Fermer
              </button>
            </div>
          </div>
        </div>
      )}
    </>
  );
}
