/** A machine whose agents report through a reverse SSH tunnel (Rust: `RemoteAgentHost`). */
export interface RemoteAgentHost {
  target: string;
  enabled: boolean;
  /** Short name for this machine's agent bubbles. */
  name?: string;
}

/**
 * Short machine label, as `remote_agents::machine_label` builds it for the hook `source`:
 * `vutien@tiens-mac-mini.tail1234.ts.net:22` -> `tiens-mac-mini`; an IP address stays whole.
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
