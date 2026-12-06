<script lang="ts">
  import { getContext, onDestroy, untrack } from 'svelte';
  import { checkLink, linkRefusalText } from '$lib/sessions/screen/remote/links';
  import type { ScreenHooks } from '$lib/sessions/screen/screen';
  import type { ScriptRunStatus } from '$lib/agent-threads/workspace/execution/project-scripts';
  import { observeScriptResult, scriptResultWords } from './script-result';
  import FindBar from '$lib/sessions/view/pane/FindBar.svelte';
  import LinkConfirm from '$lib/sessions/view/pane/LinkConfirm.svelte';
  import { webViewShell } from '$lib/web-interfaces/shell/client-shell';
  import { localPreviewPort } from '../../browser/address';
  import type { TerminalCaller } from './calls';
  import { LocalTerminalConnection } from './connection.svelte';
  import { MAX_SELECTION_CHARS, terminalExcerpt } from './selection';
  import type { AddDraftContext } from '../../../composer/context/context';
  import { TERMINAL_PORT_CONTEXT, reportedPorts, type ReportTerminalPort } from './reported-ports';

  interface Props {
    thread: string;
    calls: TerminalCaller;
    worktree?: string | undefined;
    session?: string | undefined;
    withHistory?: boolean;
    scriptReceipt?: boolean;
    area?: string;
    heading?: string;
    onContext?: AddDraftContext | undefined;
    onSessionClosed?: ((session: string) => void) | undefined;
    sideDraft?: boolean;
    onPreview?: ((thread: string, port: string) => void) | undefined;
  }

  const { thread, calls, worktree, session, withHistory = false, scriptReceipt = false, area = 'Worktree terminal', heading = 'Terminal', onContext, onSessionClosed, sideDraft = false, onPreview }: Props = $props();
  const owner = untrack(() => ({ thread, worktree, session }));
  let scriptStatus = $state.raw<ScriptRunStatus>();
  const terminal = new LocalTerminalConnection(owner.thread, ({ thread, ...command }) => {
    if (owner.session === undefined) return calls.call({ thread, ...command });
    const attach = command.kind === 'open' ? { ...command, kind: withHistory ? 'attach' as const : 'resize' as const } : command;
    return calls.call({ kind: 'session', thread, session: owner.session, command: attach });
  });

  $effect(() => {
    const { thread, session, worktree } = owner;
    const phase = terminal.phase;
    if (!scriptReceipt || session === undefined || worktree === undefined || (phase !== 'ready' && phase !== 'ended' && phase !== 'failed')) return;
    return observeScriptResult({
      session, settled: phase !== 'ready',
      read: () => calls.call({ kind: 'project_scripts', thread, worktree, action: { kind: 'status', session } }),
      update: (status) => (scriptStatus = status),
    });
  });
  let host = $state<HTMLElement>();
  let finding = $state(false);
  let confirming = $state<{ address: string; port: string | undefined }>();
  let hasSelection = $state(false);
  let atLiveEdge = $state(true);
  let actionWords = $state<string | null>(null);

  const reportPort = getContext<ReportTerminalPort | undefined>(TERMINAL_PORT_CONTEXT);
  let monitoring = true;

  onDestroy(() => {
    monitoring = false;
    confirming = undefined;
    terminal.detach();
  });

  const hooks: ScreenHooks = {
    onRenderedLine: reportPort === undefined ? undefined : reportedPorts(owner, reportPort, () =>
      monitoring && thread === owner.thread && worktree === owner.worktree && session === owner.session),
    oninput: (bytes) => terminal.input(bytes),
    onresize: (size) => terminal.resize(size),
    ontitle: () => undefined,
    onoverflow: () => terminal.overflow(),
    onfind: () => (finding = true),
    onselectionchange: (selected) => (hasSelection = selected),
    onLiveEdge: (atEdge) => (atLiveEdge = atEdge),
    allows: () => ({ copy: true, paste: terminal.phase === 'ready' }),
    oncopy: (text) => {
      void navigator.clipboard.writeText(text).catch(() => (actionWords = 'Could not copy to your clipboard.'));
    },
    onlink: (address) => {
      const check = checkLink(address);
      if (check.ok) confirming = { address: check.address, port: localPreviewPort(address) };
      else actionWords = linkRefusalText(check.reason);
    },
  };

  export function open(): void {
    const surface = host;
    if (surface === undefined) return;
    actionWords = null;
    finding = false;
    hasSelection = false;
    atLiveEdge = true;
    void terminal.open(async () => (await import('$lib/sessions/screen/screen')).openScreen(surface, hooks));
  }

  function jumpToLive(): void {
    const screen = terminal.screen;
    screen?.jumpToLive();
    screen?.focus();
  }

  async function close(): Promise<void> {
    await terminal.close();
    if (owner.session !== undefined && terminal.phase === 'ended') onSessionClosed?.(owner.session);
  }

  function addSelection(): void {
    if (onContext === undefined || thread !== owner.thread || worktree !== owner.worktree || session !== owner.session) return;
    const selection = terminal.screen?.selection() ?? '';
    if (selection.length > MAX_SELECTION_CHARS) {
      actionWords = `Select at most ${String(MAX_SELECTION_CHARS)} characters of terminal output.`;
      return;
    }
    const text = terminalExcerpt(selection);
    if (text === null) return;
    actionWords = onContext(owner.thread, {
      kind: 'terminal-excerpt', sourceThread: owner.thread, worktree: owner.worktree, terminal: owner.session ?? owner.thread, text,
    }) ? 'Terminal selection added to draft.' : 'Could not add the terminal selection to this draft.';
  }

  function measure(node: HTMLElement): () => void {
    const observer = new ResizeObserver(() => terminal.screen?.fit());
    observer.observe(node);
    return () => observer.disconnect();
  }

  function closeFind(): void {
    finding = false;
    terminal.screen?.clearFind();
    terminal.screen?.focus();
  }

  function openConfirmed(address: string): void {
    if (confirming?.address !== address) return;
    confirming = undefined;
    void webViewShell().openSystemBrowser(address).catch(() => (actionWords = 'The system browser could not open the link.'));
  }

  function usePreview(): void {
    const port = confirming?.port;
    confirming = undefined;
    if (port !== undefined && thread === owner.thread && worktree === owner.worktree) onPreview?.(owner.thread, port);
  }
</script>

<section class="drawer" aria-label={area}>
  <div class="tools">
    <h2>{heading}</h2>
    {#if terminal.phase === 'opening'}<span role="status">Opening terminal…</span>{/if}
    {#if terminal.phase === 'closing'}<span role="status">Closing terminal…</span>{/if}
    {#if scriptStatus !== undefined}<span role="status">{scriptResultWords(scriptStatus)}</span>
    {:else if terminal.phase === 'ended'}<span role="status">Terminal ended.</span>{/if}
    <div class="actions">
      {#if terminal.canOpen}<button type="button" onclick={open}>{session === undefined ? 'Open terminal' : 'Attach to terminal'}</button>{/if}
      {#if terminal.mayClose && terminal.phase !== 'opening' && terminal.phase !== 'closing'}
        <button type="button" onclick={() => void close()}>Close terminal</button>
      {/if}
      {#if onContext !== undefined && terminal.screen !== null}
        <button type="button" disabled={!hasSelection || thread !== owner.thread || worktree !== owner.worktree} onclick={addSelection}>{sideDraft ? 'Add selection to Side Chat draft' : 'Add selection to draft'}</button>
      {/if}
    </div>
  </div>
  {#if finding && terminal.screen !== null}
    <div class="find"><FindBar onfind={(text, backwards, incremental) => terminal.screen?.find(text, backwards, incremental) ?? false} onclose={closeFind} /></div>
  {/if}
  {#if terminal.problem !== null}<p role="alert">{terminal.problem}</p>{/if}
  {#if terminal.notice !== null || actionWords !== null}<p role="status">{actionWords ?? terminal.notice}</p>{/if}
  <div class="display">
    <div class="terminal" data-code-terminal-keys bind:this={host} {@attach measure}></div>
    {#if terminal.screen !== null && !atLiveEdge}
      <button type="button" class="jump" onclick={jumpToLive}>{terminal.phase === 'ended' ? 'Jump to latest output' : 'Jump to live'}</button>
    {/if}
  </div>
</section>
<LinkConfirm address={confirming?.address} onopen={openConfirmed} oncancel={() => (confirming = undefined)}
  alternative={confirming?.port !== undefined && onPreview !== undefined ? { label: 'Use port in preview', choose: usePreview } : undefined} />

<style>
  .drawer {
    display: flex;
    flex-direction: column;
    block-size: 100%;
    min-block-size: 0;
    background: var(--surface-base);
    color: var(--text);
    font-size: var(--code-text-meta);
  }

  .tools,
  .actions {
    display: flex;
    gap: var(--space-2);
    align-items: center;
  }

  .tools {
    justify-content: space-between;
    flex-wrap: wrap;
    padding: var(--space-1) var(--space-3);
  }

  .actions { flex-wrap: wrap; }

  h2 {
    margin: 0;
    font-size: inherit;
    font-weight: var(--weight-medium);
  }

  button {
    min-block-size: var(--control-sm);
    padding-inline: var(--space-2);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-md);
    background: var(--surface-raised);
    color: var(--text);
    font: inherit;
    cursor: pointer;
  }

  button:disabled {
    opacity: var(--opacity-disabled);
    cursor: default;
  }

  button:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
  }

  .display {
    position: relative;
    display: flex;
    flex: 1;
    min-block-size: 0;
  }

  .jump {
    position: absolute;
    inset-inline-end: var(--space-5);
    inset-block-end: var(--space-4);
  }

  .terminal {
    flex: 1;
    min-block-size: 0;
    margin: 0 var(--space-3) var(--space-2);
    overflow: hidden;
  }

  .terminal :global(.xterm) {
    block-size: 100%;
  }

  .find,
  p {
    margin: 0;
    padding: var(--space-1) var(--space-3);
  }

  p[role='alert'] {
    color: var(--status-down-text);
  }
</style>
