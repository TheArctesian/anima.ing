import { applyChange, askDestructiveAfter, type McpChange, type McpPermissions, type McpTool } from './permissions';
import { McpShellError, type McpShell, type McpShellProblem } from '$lib/desktop/mcp/shell';

function tool(toolset: string, name: string, kind: McpTool['kind'], needsSignIn = false): McpTool {
  return { toolset, tool: name, kind, needsSignIn, destructive: name.endsWith('_delete'), state: kind === 'read' ? 'allow' : 'off', description: `About ${name}.` };
}

/** A hub that the operator made read-only: each change tool is off. */
export const FIXTURE_TOOLS: readonly McpTool[] = [
  tool('devices', 'anima_device_get', 'read'),
  tool('devices', 'anima_device_create', 'change'),
  tool('devices', 'anima_device_delete', 'change', true),
  tool('checks', 'anima_check_list', 'read'),
  tool('checks', 'anima_check_update', 'change'),
  tool('vpn', 'anima_vpn_status', 'read'),
];

export const HUB = 'https://hub.example.com';

function shown(tools: readonly McpTool[], askDestructive: boolean): McpPermissions {
  return { hub: HUB, summary: '', askDestructive, tools };
}

export interface FakeShell extends McpShell {
  readonly writes: McpChange[];
  readProblem: McpShellProblem | null;
  writeProblem: McpShellProblem | null;
  hold: boolean;
  release: () => void;
}

export function fakeShell(start: readonly McpTool[] = FIXTURE_TOOLS): FakeShell {
  let tools = start;
  let asks = false;
  let gate: (() => void) | undefined;
  const shell: FakeShell = {
    writes: [],
    readProblem: null,
    writeProblem: null,
    hold: false,
    release: () => gate?.(),
    read: () => (shell.readProblem === null ? Promise.resolve(shown(tools, asks)) : Promise.reject(new McpShellError(shell.readProblem))),
    write: async (_hub, change) => {
      shell.writes.push(change);
      if (shell.hold) await new Promise<void>((resolve) => (gate = resolve));
      if (shell.writeProblem !== null) throw new McpShellError(shell.writeProblem);
      tools = applyChange(tools, change);
      asks = askDestructiveAfter(asks, change);
      // No tool of the fixture has a choice of its own once the switch turns.
      if (change.type === 'askDestructive') tools = tools.map((each) => (each.destructive ? { ...each, state: asks ? 'ask' : 'allow' } : each));
      return shown(tools, asks);
    },
  };
  return shell;
}
