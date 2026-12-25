/** A machine whose agents report through a reverse SSH tunnel (Rust: `RemoteAgentHost`). */
export interface RemoteAgentHost {
  target: string;
  enabled: boolean;
  /** Short name for this machine's agent bubbles. */
  name?: string;
}

/** One tunnel's state (Rust: `TunnelStatus`). */
export interface TunnelStatus {
  target: string;
  state: 'connecting' | 'connected' | 'retrying' | 'failed' | 'off';
  error?: string | null;
}

/** The state to show for a machine: off when it or the MCP server is, connecting until its tunnel reports. */
export function tunnelStatus(
  host: RemoteAgentHost,
  statuses: readonly TunnelStatus[],
  mcpEnabled: boolean,
): TunnelStatus {
  if (!host.enabled || !mcpEnabled) return { target: host.target, state: 'off' };
  return statuses.find((s) => s.target === host.target) ?? { target: host.target, state: 'connecting' };
}

/** Whether a machine that should be connected is not. */
export function isTunnelDown({ state }: TunnelStatus): boolean {
  return state === 'retrying' || state === 'failed';
}

/**
 * Short machine label, as `remote_agents::machine_label` builds it for the hook `source`:
 * `me@my-mac-mini.tail1234.ts.net:22` -> `my-mac-mini`; an IP address stays whole.
 */
export function machineLabel(target: string): string {
  const host = (target.split('@').pop() ?? target).split(':')[0];
  if (/^\d+(\.\d+){3}$/.test(host)) return host;
  return (host.split('.')[0] ?? host).slice(0, 20);
}

/**
 * Display name for a remote agent's hook `source`: the name set in the menu for the machine it
 * came from. Also matches the older `Claude-<machine>` sources.
 */
export function remoteMachineName(source: string, hosts: readonly RemoteAgentHost[]): string {
  for (const host of hosts) {
    const label = machineLabel(host.target);
    if (source === label || source === `Claude-${label}`) return host.name?.trim() || label;
  }
  return source;
}
