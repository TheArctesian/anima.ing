import { describe, expect, it } from 'vitest';
import { fakeShell, HUB } from './mcp.fixture';
import { McpPermissionsStore } from './store.svelte';

const stateOf = (store: McpPermissionsStore, name: string) => store.tools.find((each) => each.tool === name)?.state;

async function loaded(): Promise<{ store: McpPermissionsStore; shell: ReturnType<typeof fakeShell> }> {
  const shell = fakeShell();
  const store = new McpPermissionsStore(shell, HUB);
  await store.load();
  return { store, shell };
}

describe('McpPermissionsStore', () => {
  it('MCP-021: a change shows at once and is confirmed by the shell', async () => {
    const { store, shell } = await loaded();
    shell.hold = true;
    const saving = store.change({ type: 'choose', names: ['anima_check_update'], state: 'ask' });
    expect(stateOf(store, 'anima_check_update')).toBe('ask');
    await new Promise((resolve) => setTimeout(resolve, 0));
    expect(stateOf(store, 'anima_check_update')).toBe('ask');
    shell.release();
    await saving;
    expect(stateOf(store, 'anima_check_update')).toBe('ask');
    expect(store.saved).toBe('Check update: ask.');
    expect(store.problem).toBeNull();
  });

  it('MCP-021: changes reach the shell one at a time, in the order they were made', async () => {
    const { store, shell } = await loaded();
    const first = store.change({ type: 'bulk', state: 'ask' });
    const second = store.change({ type: 'choose', names: ['anima_vpn_status'], state: 'off' });
    expect(stateOf(store, 'anima_vpn_status')).toBe('off');
    await Promise.all([first, second]);
    expect(shell.writes.map((change) => change.type)).toEqual(['bulk', 'choose']);
    expect(stateOf(store, 'anima_device_get')).toBe('ask');
  });
});

describe('the switch "Ask before destructive actions"', () => {
  it('MCP-025: a switch that was not saved goes back and says so', async () => {
    const { store, shell } = await loaded();
    shell.writeProblem = 'unwritable';
    const saving = store.change({ type: 'askDestructive', on: true });
    expect(store.askDestructive).toBe(true);
    await saving;
    expect(store.askDestructive).toBe(false);
    expect(store.problem?.attempt).toBe('Ask before destructive actions to on');
  });
});
