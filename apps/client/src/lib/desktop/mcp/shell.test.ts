import { beforeEach, describe, expect, it, vi } from 'vitest';
import { desktopMcpShell, McpShellError } from './shell';
import { FIXTURE_TOOLS, HUB } from '$lib/mcp/mcp.fixture';

const shell = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock('@tauri-apps/api/core', () => ({ invoke: shell.invoke }));

beforeEach(() => {
  shell.invoke.mockReset();
});

const answer = { hub: HUB, summary: 'Tool sets on: devices.', askDestructive: false, tools: FIXTURE_TOOLS };

describe('desktopMcpShell', () => {
  it('MCP-018: reads and writes through the two shell commands, naming the hub origin and nothing else', async () => {
    shell.invoke.mockResolvedValue(answer);
    expect(await desktopMcpShell.read(HUB)).toEqual(answer);
    expect(shell.invoke).toHaveBeenLastCalledWith('mcp_permissions_read', { hubOrigin: HUB });
    const change = { type: 'reset' } as const;
    expect(await desktopMcpShell.write(HUB, change)).toEqual(answer);
    expect(shell.invoke).toHaveBeenLastCalledWith('mcp_permissions_write', { hubOrigin: HUB, change });
  });

  it('MCP-018: the shell codes become typed errors with fixed text and no path', async () => {
    shell.invoke.mockRejectedValue({ code: 'unreadable', message: '/Users/ann/.config/anima/config.json is bad' });
    const failure = await desktopMcpShell.read(HUB).catch((reason: unknown) => reason);
    expect(failure).toBeInstanceOf(McpShellError);
    expect(failure).toMatchObject({ problem: 'unreadable' });
    expect(String(failure)).not.toContain('/Users');
    shell.invoke.mockRejectedValue('command not found');
    await expect(desktopMcpShell.read(HUB)).rejects.toMatchObject({ problem: 'failed' });
  });

  it.each([
    ['a malformed tools row', { hub: HUB, summary: '', askDestructive: false, tools: [{ tool: 'x' }] }],
    ['no switch', { hub: HUB, summary: '', tools: FIXTURE_TOOLS }],
    ['no answer', null],
  ])('MCP-018: an answer that is not permissions (%s) is a failure, not a blank panel', async (_name, bad) => {
    shell.invoke.mockResolvedValue(bad);
    await expect(desktopMcpShell.read(HUB)).rejects.toMatchObject({ problem: 'failed' });
  });
});
