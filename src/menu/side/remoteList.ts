// The remote agents of the System tab: the list of machines, their tunnel's state and the setup texts to copy.
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import {
  isTunnelDown,
  machineLabel,
  tunnelStatus,
  type RemoteAgentHost,
  type TunnelStatus,
} from '../../agents/remoteAgents';
import { t } from '../../i18n';
import { copyAndTell } from './controls';
import { applySettingsPatch } from './save';
import { settings } from './state';

let remoteStatuses: TunnelStatus[] = [];
// Mirrors remote_agents::is_valid_target (the backend drops anything else).
const REMOTE_TARGET_RE = /^(?![-@])[A-Za-z0-9._-]+(@(?!-)[A-Za-z0-9._-]+)?(:[1-9][0-9]{0,4})?$/;

function remoteHosts(): RemoteAgentHost[] {
  return Array.isArray(settings.remoteAgents) ? settings.remoteAgents : [];
}

function remoteSwitch(host: RemoteAgentHost): HTMLButtonElement {
  const sw = document.createElement('button');
  sw.type = 'button';
  sw.className = `remote-switch${host.enabled ? ' is-on' : ''}`;
  sw.dataset.action = 'remote-toggle';
  sw.dataset.host = host.target;
  sw.setAttribute('role', 'switch');
  sw.setAttribute('aria-checked', String(host.enabled));
  sw.setAttribute('aria-label', host.target);
  sw.innerHTML = '<span class="toggle-track" aria-hidden="true"><span class="toggle-thumb"></span></span>';
  return sw;
}

function remoteButton(host: string, action: string, label: string): HTMLButtonElement {
  const b = document.createElement('button');
  b.type = 'button';
  b.className = 'mcp-copy-btn';
  b.dataset.action = action;
  b.dataset.host = host;
  b.textContent = t(label);
  return b;
}

function remoteStatus(host: RemoteAgentHost): TunnelStatus {
  return tunnelStatus(host, remoteStatuses, !!settings.mcpEnabled);
}

/** A red dot on the System tab while a machine that should be connected is not; its tooltip names them. */
function renderTabBadge(): void {
  const tab = document.querySelector<HTMLElement>('[data-tab="system"]');
  if (!tab) return;
  const down = remoteHosts().flatMap((host) => {
    const status = remoteStatus(host);
    return isTunnelDown(status) ? [`${host.name || host.target}: ${t(`menu.remote_state_${status.state}`)}`] : [];
  });
  tab.classList.toggle('has-alert', down.length > 0);
  tab.title = down.join('\n');
}

function remoteRow(host: RemoteAgentHost): HTMLLIElement {
  const status = remoteStatus(host);
  const { state } = status;
  const li = document.createElement('li');
  li.className = 'remote-row';
  const dot = document.createElement('span');
  dot.className = 'remote-dot';
  dot.dataset.state = state;
  const main = document.createElement('div');
  main.className = 'remote-main';
  const name = document.createElement('span');
  name.className = 'remote-target';
  name.textContent = host.target;
  name.title = host.target;
  const stateEl = document.createElement('span');
  stateEl.className = 'remote-state';
  const err = isTunnelDown(status) && status.error ? ` · ${status.error}` : '';
  stateEl.textContent = `${t(`menu.remote_state_${state}`)}${err}`;
  const nameInput = document.createElement('input');
  nameInput.className = 'remote-input remote-name';
  nameInput.type = 'text';
  nameInput.maxLength = 24;
  nameInput.spellcheck = false;
  nameInput.value = host.name ?? '';
  nameInput.placeholder = machineLabel(host.target);
  nameInput.title = t('menu.remote_name_title');
  nameInput.dataset.host = host.target;
  main.append(name, stateEl, nameInput);
  const actions = document.createElement('div');
  actions.className = 'remote-actions';
  const sw = remoteSwitch(host);
  const mk = (action: string, label: string) => remoteButton(host.target, action, label);
  if (state === 'failed') actions.append(mk('remote-retry', 'menu.remote_retry'));
  actions.append(
    mk('remote-copy-key', 'menu.remote_copy_key'),
    mk('remote-copy-hook', 'menu.remote_copy_hook'),
    mk('remote-remove', 'menu.remote_remove'),
  );
  li.append(dot, main, sw, actions);
  // ssh says "Permission denied (publickey…)" until this app's key is on that machine.
  if (state === 'failed' && status.error?.includes('Permission denied')) {
    const help = document.createElement('div');
    help.className = 'remote-help';
    const text = document.createElement('p');
    text.textContent = t('menu.remote_help_denied', { target: host.target });
    help.append(text, mk('remote-copy-install', 'menu.remote_copy_install'));
    li.append(help);
  }
  return li;
}

export function renderRemoteAgents(): void {
  renderTabBadge();
  const list = document.getElementById('remote-agents-list');
  if (!list) return;
  // Don't rebuild under the user's typing; the name input saves on change and re-renders then.
  if (list.contains(document.activeElement) && document.activeElement instanceof HTMLInputElement) return;
  list.replaceChildren(...remoteHosts().map(remoteRow));
}

async function loadRemotePeers(): Promise<void> {
  const datalist = document.getElementById('remote-agent-peers');
  if (!datalist) return;
  const peers = await invoke<string[]>('remote_agents_tailscale_peers').catch(() => [] as string[]);
  datalist.replaceChildren(
    ...peers.map((p) => {
      const opt = document.createElement('option');
      opt.value = p;
      return opt;
    }),
  );
}

function addRemoteHost(): void {
  const input = document.getElementById('remote-agent-input') as HTMLInputElement | null;
  if (!input) return;
  const value = input.value.trim();
  if (!REMOTE_TARGET_RE.test(value)) {
    input.setAttribute('aria-invalid', 'true');
    input.title = t('menu.remote_invalid');
    return;
  }
  input.removeAttribute('aria-invalid');
  input.title = '';
  const hosts = remoteHosts();
  if (!hosts.some((h) => h.target.toLowerCase() === value.toLowerCase())) {
    void applySettingsPatch({ remoteAgents: [...hosts, { target: value, enabled: true }] });
  }
  input.value = '';
}

type RemoteCopyAction = 'remote-copy-key' | 'remote-copy-hook' | 'remote-copy-install';
const REMOTE_COPY_LABELS: Record<RemoteCopyAction, string> = {
  'remote-copy-key': 'menu.remote_copy_key',
  'remote-copy-hook': 'menu.remote_copy_hook',
  'remote-copy-install': 'menu.remote_copy_install',
};

function copyRemote(action: RemoteCopyAction, host: string, btn: HTMLElement): Promise<void> {
  return copyAndTell(btn, REMOTE_COPY_LABELS[action], () =>
    action === 'remote-copy-key'
      ? invoke('remote_agents_key_line')
      : action === 'remote-copy-install'
        ? invoke('remote_agents_install_command')
        : invoke('remote_agents_hook_setup', { target: host }),
  );
}

/** A click on one of this list's buttons; false when `action` is not one of them. */
export function onRemoteAction(action: string | undefined, target: HTMLElement): boolean {
  const host = target.dataset.host;
  switch (action) {
    case 'remote-add':
      addRemoteHost();
      return true;
    case 'remote-toggle':
    case 'remote-remove': {
      const hosts = remoteHosts();
      const next =
        action === 'remote-remove'
          ? hosts.filter((h) => h.target !== host)
          : hosts.map((h) => (h.target === host ? { ...h, enabled: !h.enabled } : h));
      void applySettingsPatch({ remoteAgents: next });
      return true;
    }
    case 'remote-retry':
      if (host) void invoke('remote_agents_retry', { target: host });
      return true;
    case 'remote-copy-key':
    case 'remote-copy-hook':
    case 'remote-copy-install':
      if (host) void copyRemote(action, host, target);
      return true;
    default:
      return false;
  }
}

/** Only inside Tauri: the tunnels' state comes from the Rust side. */
export async function startRemoteList(): Promise<void> {
  await listen<TunnelStatus[]>('kuro-remote-status', (ev) => {
    remoteStatuses = ev.payload;
    renderRemoteAgents();
  });
  remoteStatuses = await invoke<TunnelStatus[]>('remote_agents_status').catch(() => [] as TunnelStatus[]);
  renderRemoteAgents();
  void loadRemotePeers();
  const remoteList = document.getElementById('remote-agents-list');
  remoteList?.addEventListener('change', (e) => {
    const input = e.target;
    if (!(input instanceof HTMLInputElement) || !input.classList.contains('remote-name')) return;
    const name = input.value.trim().slice(0, 24);
    const next = remoteHosts().map((h) =>
      h.target === input.dataset.host ? { ...h, name: name || undefined } : h,
    );
    input.blur();
    void applySettingsPatch({ remoteAgents: next });
  });
  remoteList?.addEventListener('keydown', (e) => {
    if (e.key === 'Enter' && e.target instanceof HTMLInputElement) e.target.blur();
  });
  document.getElementById('remote-agent-input')?.addEventListener('keydown', (e) => {
    if (e.key === 'Enter') {
      e.preventDefault();
      addRemoteHost();
    }
  });
}
