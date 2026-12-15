export function settings(profiles: Record<string, string>) {
  return {
    killSwitch: profiles.killSwitch !== 'off',
    autoReconnect: profiles.autoReconnect !== 'off',
    publicIp: profiles.publicIp === 'on',
    dns: (profiles.dns ?? '').trim(),
    apps: (profiles.apps ?? '').split(',').map((name) => name.trim()).filter(Boolean),
    bypass: (profiles.bypass ?? '').split(/[,\s]+/).filter(Boolean),
  };
}
