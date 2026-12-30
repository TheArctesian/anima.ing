import { MACHINE_UPDATES_SECTION } from '$lib/updates/machines/section';
import type { IndexEntry } from '$lib/page/contents/PageIndex.svelte';

/** What this platform can show: the Hub, Stay awake, Updates and MCP sections are desktop only (CLI-002, AWK-004, UPD-006, MCP-023). */
export interface IndexShown {
  readonly keyStore: boolean;
  readonly remoteAccess?: boolean;
  readonly localHub?: boolean;
  readonly localModels?: boolean;
  readonly linkDevices?: boolean;
  /** A phone only: the phone bar has no place for the Logs page (MOB-010, MOB-013). */
  readonly logs?: boolean;
  readonly agentThreads?: boolean;
  readonly leave?: boolean;
  readonly stayAwake: boolean;
  readonly voiceControl?: boolean;
  readonly runnerReport?: boolean;
  readonly desktopRows: boolean;
  readonly mcpPermissions: boolean;
  /** False on a hub that Anima.ing hosts: it has no VPN (R-222). */
  readonly vpn: boolean;
  /** True only on a hub that Anima.ing hosts: a self-hosted hub has no plan (HM-T68). */
  readonly billing?: boolean;
}

/** SET-001. */
export const SECTIONS = {
  account: { id: 'settings-account', title: 'Account', icon: 'carbon:user-avatar', description: 'Manage your sign-in for this hub.' },
  leave: { id: 'settings-leave', title: 'Leave', icon: 'carbon:logout', description: 'Sign out and forget this hub.' },
  hub: { id: 'settings-hub', title: 'Hub', icon: 'carbon:network-enterprise', description: 'The hub this app talks to.' },
  // The figures come from the Anima.ing account, never from the hub (HMD-073, HM-T68).
  billing: { id: 'settings-billing', title: 'Plan and billing', icon: 'carbon:tag', description: 'The plan of this hub, its price, the use of this month and the invoice.' },
  // On a phone only: the way to the Logs page, which a computer has as a panel on each page (MOB-010, MOB-013).
  logs: { id: 'settings-logs', title: 'Logs', icon: 'carbon:catalog', href: '/logs', listed: true, description: 'What every device and the hub reported.' },
  // Routes is a section of Hosting (HSE-010); the index opens it there.
  routes: { id: 'settings-routes', title: 'Routes in Hosting', icon: 'carbon:server-dns', href: '/hosting/routes', description: 'Names of yours that the hub sends to your applications.' },
  remoteAccess: { id: 'settings-remote-access', title: 'Remote access', icon: 'carbon:remote-connection', description: 'Connections to this computer from your other devices.' },
  voice: { id: 'settings-voice', title: 'Voice control', icon: 'carbon:microphone', description: 'Experimental. Hold a key and speak to this Mac. For now it only shows the words that it hears.' },
  // Visibility follows the same shell/hub state as the content (FRN-006, FRN-009).
  localHub: { id: 'settings-local-hub', title: "This computer's hub", icon: 'carbon:bare-metal-server', description: 'The hub on this computer, its database and link.' },
  linkDevices: { id: 'settings-link-devices', title: 'Devices on the link', icon: 'carbon:remote-connection', description: 'Devices that reach this hub over the link.' },
  stayAwake: { id: 'settings-stay-awake', title: 'Stay awake', icon: 'carbon:power', description: 'Keeps this computer on for a hub or agent.' },
  localModels: { id: 'settings-local-models', title: 'Local models', icon: 'carbon:chip', description: 'Trusted model servers for Chat and Code on this computer.' },
  runner: { id: 'settings-runner', title: 'Runner capabilities', icon: 'carbon:chip', description: 'Memory, storage, power, and thermal state.' },
  appearance: { id: 'settings-appearance', title: 'Appearance', icon: 'carbon:color-palette', description: 'Choose a theme and typeface for this device.' },
  // The settings of Code are a group of this page, not a window of their own (OD-THR61, R-353; task TC6).
  codeAppearance: { id: 'settings-code-appearance', title: 'Code appearance', icon: 'carbon:code', description: 'How the Code page shows chats on this device.' },
  codeNotifications: { id: 'settings-code-notifications', title: 'Code notifications', icon: 'carbon:notification', description: 'Which local Code events notify you and when.' },
  codeShortcuts: { id: 'settings-code-shortcuts', title: 'Code shortcuts', icon: 'carbon:code', description: 'Keyboard shortcuts for Code on this device.' },
  notifications: { id: 'settings-notifications', title: 'Notifications', icon: 'carbon:notification', description: 'Choose where you’d like to receive alerts.' },
  checkDefaults: { id: 'settings-check-defaults', title: 'Default check settings', icon: 'carbon:settings-adjust', description: 'New checks start with these settings.' },
  retention: { id: 'settings-retention', title: 'Data retention', icon: 'carbon:data-backup', description: 'How long the hub keeps records.' },
  updates: { id: 'settings-updates', title: 'App and tools', icon: 'carbon:update-now', description: "Version, command line tool, log and release builds." },
  // A function of the hub, so it shows on every platform (U7 of daemon-and-hub-update-plan.md).
  machineUpdates: { id: MACHINE_UPDATES_SECTION, title: 'Machine updates', icon: 'carbon:update-now', description: 'The daemon on each machine: releases, rollouts and automatic updates.' },
  apiKeys: { id: 'settings-api-keys', title: 'API keys', icon: 'carbon:api-key', description: "Keys for programs that call the hub's GraphQL API." },
  integrations: { id: 'settings-integrations', title: 'Integrations', icon: 'carbon:link', description: 'The accounts that this hub uses: coding agents, GitHub and your own clouds. Keys stay in the hub.' },
  mcp: { id: 'settings-mcp', title: 'MCP', icon: 'carbon:security', description: 'What coding agents may do through anima mcp on this computer.' },
  outside: { id: 'settings-outside-connections', title: 'Outside connections', icon: 'carbon:earth', description: 'The outside service of the device map: what it receives, and whether it is on.' },
  vpn: { id: 'settings-vpn', title: 'VPN', icon: 'carbon:connect', description: 'How the hub reaches each site, and when each VPN key expires.' },
} as const satisfies Record<string, IndexEntry & { readonly description: string }>;

/** In the page's order (R-224, OD-THR61). */
export const GROUPS = { hub: 'Hub and account', computer: 'This computer', code: 'Code', connections: 'Connections' } as const;

/** The entry when its flag is set; a flag that is not given is not set. */
const when = (flag: boolean | undefined, entry: IndexEntry): IndexEntry | false => flag === true && entry;

/** WP-50 F-10, R-224. */
export function indexOf(shown: IndexShown): readonly IndexEntry[] {
  const { account, hub, billing, logs, leave, remoteAccess, localHub, linkDevices, routes, stayAwake, appearance, codeAppearance, codeShortcuts, codeNotifications, runner, notifications, checkDefaults, retention, machineUpdates, updates, apiKeys, integrations, mcp, outside, vpn } = SECTIONS;
  const groups: readonly (readonly [string, readonly (IndexEntry | false)[]])[] = [
    [GROUPS.hub, [when(shown.logs, logs), account, when(shown.billing, billing), when(shown.keyStore, hub), when(shown.linkDevices, linkDevices), routes, notifications, checkDefaults, retention, machineUpdates]],
    [GROUPS.computer, [when(shown.remoteAccess, remoteAccess), when(shown.voiceControl, SECTIONS.voice), when(shown.localHub, localHub), when(shown.stayAwake, stayAwake), appearance, when(shown.localModels, SECTIONS.localModels), when(shown.runnerReport, runner), when(shown.desktopRows, updates), when(shown.mcpPermissions, mcp)]],
    [GROUPS.code, [codeAppearance, when(shown.agentThreads, codeShortcuts), when(shown.agentThreads, codeNotifications)]],
    [GROUPS.connections, [integrations, apiKeys, when(shown.vpn, vpn), outside, when(shown.leave, leave)]],
  ];
  return groups.flatMap(([group, entries]) => entries.filter((entry) => entry !== false).map((entry) => ({ ...entry, group })));
}
