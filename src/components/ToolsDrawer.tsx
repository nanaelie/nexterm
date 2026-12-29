import { useState } from 'react';
import { Play, Plus, RefreshCw, Server, Trash2, X } from 'lucide-react';
import {
  getNetworkSnapshot,
  isSocketExposed,
  isVpnInterface,
  type ListeningSocket,
  type NetworkInterface,
} from '../security/network';
import {
  loadSnippets,
  loadSshProfiles,
  saveSnippets,
  saveSshProfiles,
  type Snippet,
  type SshProfile,
} from '../store/devTools';

export type DrawerTab = 'network' | 'snippets' | 'ssh';

interface ToolsDrawerProps {
  activeTab: DrawerTab;
  onTabChange: (tab: DrawerTab) => void;
  onRunCommand: (command: string) => void;
  onClose: () => void;
}

export function ToolsDrawer({
  activeTab,
  onTabChange,
  onRunCommand,
  onClose,
}: ToolsDrawerProps) {
  const [snapshot, setSnapshot] = useState<{
    interfaces: NetworkInterface[];
    sockets: ListeningSocket[];
  }>(() => getNetworkSnapshot());

  const [snippets, setSnippets] = useState<Snippet[]>(() => loadSnippets());
  const [snippetFilter, setSnippetFilter] = useState('');
  const [newSnippetName, setNewSnippetName] = useState('');
  const [newSnippetCmd, setNewSnippetCmd] = useState('');
  const [addingSnippet, setAddingSnippet] = useState(false);

  const [profiles, setProfiles] = useState<SshProfile[]>(() => loadSshProfiles());
  const [addingSsh, setAddingSsh] = useState(false);
  const [sshName, setSshName] = useState('');
  const [sshUser, setSshUser] = useState('admin');
  const [sshHost, setSshHost] = useState('');
  const [sshPort, setSshPort] = useState(22);

  const handleAddSnippet = () => {
    if (!newSnippetName.trim() || !newSnippetCmd.trim()) return;
    const next: Snippet[] = [
      {
        id: crypto.randomUUID?.() ?? String(Date.now()),
        name: newSnippetName.trim(),
        command: newSnippetCmd.trim(),
        category: 'Custom',
      },
      ...snippets,
    ];
    setSnippets(next);
    saveSnippets(next);
    setNewSnippetName('');
    setNewSnippetCmd('');
    setAddingSnippet(false);
  };

  const handleDeleteSnippet = (id: string) => {
    const next = snippets.filter((s) => s.id !== id);
    setSnippets(next);
    saveSnippets(next);
  };

  const handleAddSsh = () => {
    if (!sshHost.trim()) return;
    const next: SshProfile[] = [
      {
        id: crypto.randomUUID?.() ?? String(Date.now()),
        name: sshName.trim() || sshHost.trim(),
        user: sshUser.trim() || 'admin',
        host: sshHost.trim(),
        port: Number(sshPort) || 22,
      },
      ...profiles,
    ];
    setProfiles(next);
    saveSshProfiles(next);
    setSshName('');
    setSshHost('');
    setSshPort(22);
    setAddingSsh(false);
  };

  const handleDeleteSsh = (id: string) => {
    const next = profiles.filter((p) => p.id !== id);
    setProfiles(next);
    saveSshProfiles(next);
  };

  const visibleSnippets = snippets.filter((s) => {
    const q = snippetFilter.trim().toLowerCase();
    if (!q) return true;
    return (
      s.name.toLowerCase().includes(q) ||
      s.command.toLowerCase().includes(q) ||
      s.category.toLowerCase().includes(q)
    );
  });

  return (
    <aside className="network-panel" aria-label="Panneau outils développeur">
      <div className="drawer-tabs">
        <div className="drawer-segmented">
          <button
            type="button"
            className={`drawer-tab-btn ${activeTab === 'snippets' ? 'active' : ''}`}
            onClick={() => onTabChange('snippets')}
          >
            Snippets
          </button>
          <button
            type="button"
            className={`drawer-tab-btn ${activeTab === 'ssh' ? 'active' : ''}`}
            onClick={() => onTabChange('ssh')}
          >
            SSH
          </button>
          <button
            type="button"
            className={`drawer-tab-btn ${activeTab === 'network' ? 'active' : ''}`}
            onClick={() => onTabChange('network')}
          >
            Réseau
          </button>
        </div>
        <button type="button" className="flat" title="Fermer" onClick={onClose}>
          <X size={14} />
        </button>
      </div>

      {activeTab === 'network' && (
        <div className="network-panel-scroll">
          <div className="drawer-subhead">
            <span className="section" style={{ marginTop: 0 }}>
              Interfaces
            </span>
            <button
              type="button"
              className="flat"
              title="Actualiser"
              onClick={() => setSnapshot(getNetworkSnapshot())}
            >
              <RefreshCw size={12} />
            </button>
          </div>
          {snapshot.interfaces.map((iface) => {
            const state = iface.up ? 'up' : 'down';
            const kind = isVpnInterface(iface) ? ' · vpn' : '';
            return (
              <div key={iface.name} className="drawer-row-static">
                <div className="mono">{`${iface.name} · ${state}${kind}`}</div>
                {iface.addresses.map((addr) => (
                  <div key={addr} className="hint mono" style={{ paddingLeft: 8 }}>
                    {addr}
                  </div>
                ))}
              </div>
            );
          })}

          <div className="section" style={{ marginTop: 10 }}>
            Ports en écoute
          </div>
          {snapshot.sockets.map((socket) => {
            const owner = socket.process ?? 'autre utilisateur';
            const exposed = isSocketExposed(socket);
            return (
              <div
                key={`${socket.protocol}-${socket.address}-${socket.port}`}
                className="drawer-row-static"
              >
                <div className={exposed ? 'warning mono' : 'mono'}>
                  {`${socket.protocol.padEnd(4)} ${String(socket.port).padStart(5)}  ${owner}`}
                </div>
                <div className="hint mono" style={{ paddingLeft: 8 }}>
                  {socket.address}
                </div>
              </div>
            );
          })}

          <div className="hint" style={{ marginTop: 10 }}>
            Orange : non limité à localhost. Bac à sable navigateur : aperçu simulé des interfaces
            et ports locaux.
          </div>
        </div>
      )}

      {activeTab === 'snippets' && (
        <div className="network-panel-scroll">
          <div className="drawer-subhead">
            <input
              type="text"
              className="nt-input"
              placeholder="Filtrer les commandes..."
              value={snippetFilter}
              onChange={(e) => setSnippetFilter(e.target.value)}
              style={{ flex: 1, minHeight: 26 }}
            />
            <button
              type="button"
              className="flat"
              title="Ajouter un snippet"
              onClick={() => setAddingSnippet((v) => !v)}
            >
              <Plus size={14} />
            </button>
          </div>

          {addingSnippet && (
            <div className="drawer-form">
              <input
                type="text"
                className="nt-input"
                placeholder="Nom"
                value={newSnippetName}
                onChange={(e) => setNewSnippetName(e.target.value)}
              />
              <input
                type="text"
                className="nt-input mono"
                placeholder="Commande"
                value={newSnippetCmd}
                onChange={(e) => setNewSnippetCmd(e.target.value)}
                onKeyDown={(e) => {
                  if (e.key === 'Enter') handleAddSnippet();
                }}
              />
              <div style={{ display: 'flex', gap: 6 }}>
                <button type="button" className="nt-btn" style={{ flex: 1 }} onClick={handleAddSnippet}>
                  Enregistrer
                </button>
                <button
                  type="button"
                  className="nt-btn"
                  onClick={() => setAddingSnippet(false)}
                >
                  Annuler
                </button>
              </div>
            </div>
          )}

          {visibleSnippets.map((s) => (
            <div key={s.id} className="drawer-item">
              <div className="drawer-item-top">
                <span className="drawer-item-title">{s.name}</span>
                <div style={{ display: 'flex', gap: 2 }}>
                  <button
                    type="button"
                    className="flat"
                    title="Exécuter"
                    onClick={() => onRunCommand(s.command)}
                  >
                    <Play size={12} />
                  </button>
                  <button
                    type="button"
                    className="flat window-close"
                    title="Supprimer"
                    onClick={() => handleDeleteSnippet(s.id)}
                  >
                    <Trash2 size={12} />
                  </button>
                </div>
              </div>
              <code className="drawer-item-cmd mono">{s.command}</code>
              <div className="hint" style={{ fontSize: 10 }}>{s.category}</div>
            </div>
          ))}
        </div>
      )}

      {activeTab === 'ssh' && (
        <div className="network-panel-scroll">
          <div className="drawer-subhead">
            <span className="section" style={{ marginTop: 0 }}>
              Profils SSH
            </span>
            <button
              type="button"
              className="flat"
              title="Nouveau profil SSH"
              onClick={() => setAddingSsh((v) => !v)}
            >
              <Plus size={14} />
            </button>
          </div>

          {addingSsh && (
            <div className="drawer-form">
              <input
                type="text"
                className="nt-input"
                placeholder="Nom du serveur"
                value={sshName}
                onChange={(e) => setSshName(e.target.value)}
              />
              <div style={{ display: 'flex', gap: 6 }}>
                <input
                  type="text"
                  className="nt-input mono"
                  placeholder="user"
                  value={sshUser}
                  onChange={(e) => setSshUser(e.target.value)}
                  style={{ width: 90 }}
                />
                <input
                  type="number"
                  className="nt-input mono"
                  placeholder="Port"
                  value={sshPort}
                  onChange={(e) => setSshPort(Number(e.target.value) || 22)}
                  style={{ width: 72 }}
                />
              </div>
              <input
                type="text"
                className="nt-input mono"
                placeholder="host.example.com"
                value={sshHost}
                onChange={(e) => setSshHost(e.target.value)}
                onKeyDown={(e) => {
                  if (e.key === 'Enter') handleAddSsh();
                }}
              />
              <div style={{ display: 'flex', gap: 6 }}>
                <button type="button" className="nt-btn" style={{ flex: 1 }} onClick={handleAddSsh}>
                  Ajouter
                </button>
                <button type="button" className="nt-btn" onClick={() => setAddingSsh(false)}>
                  Annuler
                </button>
              </div>
            </div>
          )}

          {profiles.map((p) => {
            const cmd =
              p.port && p.port !== 22
                ? `ssh -p ${p.port} ${p.user}@${p.host}`
                : `ssh ${p.user}@${p.host}`;
            return (
              <div key={p.id} className="drawer-item">
                <div className="drawer-item-top">
                  <span className="drawer-item-title" style={{ display: 'flex', alignItems: 'center', gap: 6 }}>
                    <Server size={12} style={{ color: 'var(--accent)' }} />
                    {p.name}
                  </span>
                  <div style={{ display: 'flex', gap: 2 }}>
                    <button
                      type="button"
                      className="flat"
                      title="Ouvrir la session"
                      onClick={() => onRunCommand(cmd)}
                    >
                      <Play size={12} />
                    </button>
                    <button
                      type="button"
                      className="flat window-close"
                      title="Supprimer"
                      onClick={() => handleDeleteSsh(p.id)}
                    >
                      <Trash2 size={12} />
                    </button>
                  </div>
                </div>
                <code className="drawer-item-cmd mono">{`${p.user}@${p.host}:${p.port}`}</code>
                {p.note && <div className="hint" style={{ fontSize: 10 }}>{p.note}</div>}
              </div>
            );
          })}
          <div className="hint" style={{ marginTop: 8 }}>
            Déclenche l’alerte SSH (cadre orange & badge) dans le terminal actif.
          </div>
        </div>
      )}
    </aside>
  );
}
