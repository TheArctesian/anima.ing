import type { IndexEntry } from '$lib/page/contents/PageIndex.svelte';

const TERMS: Readonly<Record<string, string>> = {
  'settings-logs': 'events errors warnings audit history',
  'settings-account': 'sign in sign out login logout account command line approval sessions',
  'settings-billing': 'plan price pricing billing invoice usage hours amount month subscription payment card',
  'settings-hub': 'address connection server sign out change hub link',
  'settings-link-devices': 'invite device revoke key expiry connection computers enrollment enrolment unenroll daemon runner nodes remote access',
  'settings-remote-access': 'remote desktop rdp vnc screen sharing terminal ssh permissions credentials provider sign-in remote access',
  'settings-local-hub': 'database server recovery backup hub key start stop',
  'settings-stay-awake': 'sleep power idle awake',
  'settings-appearance': 'theme light dark colours colors palette motion animation fonts typeface config configuration file settings json',
  'settings-local-models': 'port localhost loopback endpoints ollama lm studio openai compatible chat code',
  'settings-updates': 'app version updates update install command line cli log folder builds release stable nightly channel',
  'settings-mcp': 'agents permissions tools mcp',
  'settings-code-appearance': 'chat font contrast width code',
  'settings-code-notifications': 'desktop alerts approvals questions failed finished turns quiet hours',
  'settings-code-shortcuts': 'keyboard keys keybindings',
  'settings-notifications': 'alerts email quiet hours days channels',
  'settings-check-defaults': 'check interval timeout retry defaults',
  'settings-retention': 'history storage retention records logs',
  'settings-outside-connections': 'map privacy worldwide streets buildings tiles openfreemap openstreetmap third party external internet ip address',
  'settings-integrations': 'accounts sources github claude code codex agents sign-in cloud hetzner digitalocean vultr aws amazon azure google ovhcloud proxmox dawarich connect servers',
  'settings-api-keys': 'api keys tokens graphql programs',
};

export function matchingSections(entries: readonly IndexEntry[], query: string): readonly IndexEntry[] {
  const words = query.toLocaleLowerCase().trim().split(/\s+/);
  return entries.filter((entry) => {
    const text = `${entry.title} ${entry.group ?? ''} ${TERMS[entry.id] ?? ''}`.toLocaleLowerCase();
    return words.every((word) => text.includes(word));
  });
}
