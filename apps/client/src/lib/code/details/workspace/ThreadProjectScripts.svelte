<script lang="ts">
  import { onMount, tick } from 'svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import Field from '$lib/forms/field/Field.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import { isMac } from '$lib/platform/mac';
  import type { ProjectScript, ProjectScriptsReply, ProjectScriptsRequest } from '$lib/agent-threads/workspace/execution/project-scripts';
  import type { TerminalReply } from '$lib/agent-threads/workspace/terminal';
  import type { TerminalCalls } from '../../panel/terminal/local/calls';
  import CodeIcon from '../../icons/CodeIcon.svelte';
  import type { Scripts } from '../model';
  import Control from '../row/Control.svelte';
  import ScriptsRow from './ScriptsRow.svelte';

  interface Props {
    thread: string;
    worktree: string;
    calls: TerminalCalls;
    onLaunch: (thread: string, worktree: string, session: string) => void;
  }

  type Dialog = { readonly mode: 'edit'; readonly script?: ProjectScript } | { readonly mode: 'run'; readonly script: ProjectScript };
  const { thread, worktree, calls, onLaunch }: Props = $props();
  const mac = typeof navigator !== 'undefined' && isMac(navigator.userAgent);
  const id = $props.id();
  let current = false;
  let catalog = $state.raw<ProjectScriptsReply>();
  let dialog = $state.raw<Dialog>();
  let primary = $state<string>();
  let draftId = $state<string>();
  let name = $state('');
  let command = $state('');
  let busy = $state(false);
  let problem = $state('');
  let uncertain = $state<string>();
  let controls = $state<HTMLElement>();
  const details = $derived<Scripts>({
    scripts: catalog?.scripts.map(({ id, name }, at) => ({
      id, name, icon: 'play', shortcut: at < 9 ? `${mac ? '⌥⌘' : 'Ctrl+Alt+'}${String(at + 1)}` : undefined,
    })) ?? [],
    primary,
  });

  onMount(() => {
    current = true;
    return () => { current = false; };
  });

  async function load(): Promise<void> {
    if (busy) return;
    busy = true;
    problem = '';
    const loaded = await request({ kind: 'list' });
    if (!current) return;
    busy = false;
    if (accept(loaded)) {
      await tick();
      if (current) controls?.querySelector('button')?.focus();
    } else {
      problem = loaded.kind === 'refused' ? loaded.words : 'Project scripts are unavailable on this runner.';
    }
  }

  function request(action: ProjectScriptsRequest['action']): Promise<TerminalReply> {
    return calls.call({ kind: 'project_scripts', thread, worktree, action });
  }

  function accept(reply: TerminalReply): boolean {
    if (!current || reply.kind !== 'project_scripts' || reply.worktree !== worktree) return false;
    catalog = reply;
    return true;
  }

  function open(mode: Dialog['mode'], script?: ProjectScript): void {
    if (mode === 'run' && script === undefined) return;
    problem = '';
    uncertain = undefined;
    name = script?.name ?? '';
    command = script?.command ?? '';
    draftId = mode === 'edit' ? script?.id ?? crypto.randomUUID() : undefined;
    dialog = mode === 'run' && script !== undefined ? { mode, script } : script === undefined ? { mode: 'edit' } : { mode: 'edit', script };
  }

  function selected(id: string): ProjectScript | undefined {
    return catalog?.scripts.find((script) => script.id === id);
  }

  function close(): void {
    if (!busy) dialog = undefined;
  }

  function shortcutSlot(event: KeyboardEvent): number | undefined {
    const mod = mac ? event.metaKey && !event.ctrlKey : event.ctrlKey && !event.metaKey;
    if (!mod || !event.altKey || event.shiftKey) return undefined;
    const digit = /^Digit([1-9])$/u.exec(event.code)?.[1];
    return digit === undefined ? undefined : Number(digit) - 1;
  }

  function shortcut(event: KeyboardEvent): void {
    if (event.defaultPrevented || event.repeat || dialog !== undefined) return;
    if (!(event.target instanceof Element) || !controls?.contains(event.target)) return;
    const slot = shortcutSlot(event);
    const script = slot === undefined ? undefined : catalog?.scripts[slot];
    if (script === undefined) return;
    event.preventDefault();
    open('run', script);
  }

  async function update(action: ProjectScriptsRequest['action']): Promise<void> {
    if (busy) return;
    busy = true;
    problem = '';
    const reply = await request(action);
    if (!current) return;
    busy = false;
    if (accept(reply)) close();
    else problem = reply.kind === 'refused' ? reply.words : 'The runner could not confirm the project script change.';
  }

  async function run(script: ProjectScript): Promise<void> {
    if (busy || uncertain !== undefined) return;
    busy = true;
    problem = '';
    const selection = { id: script.id, revision: script.revision };
    const prepared = await request({ kind: 'prepare', ...selection });
    if (!current) return;
    if (prepared.kind !== 'script_prepared') {
      busy = false;
      problem = prepared.kind === 'refused' ? prepared.words : 'The runner could not prepare this script launch.';
      return;
    }
    const session = prepared.session;
    const started = await request({ kind: 'run', ...selection, session, rows: 24, cols: 80 });
    if (!current) return;
    busy = false;
    if (started.kind === 'ready') {
      primary = script.id;
      close();
      onLaunch(thread, worktree, session);
    } else if (started.kind === 'refused' && started.delivery === 'unknown') {
      uncertain = session;
      problem = 'The runner did not confirm the launch. Check the terminal before running the script again.';
    } else {
      problem = started.kind === 'refused' ? started.words : 'The runner did not confirm the script launch.';
    }
  }

  function submit(event: SubmitEvent): void {
    event.preventDefault();
    if (dialog?.mode === 'run') void run(dialog.script);
    else if (dialog?.mode === 'edit' && draftId !== undefined && name.trim() !== '' && command.trim() !== '') {
      const previous = dialog.script;
      const draft = { id: draftId, name, command };
      void update(previous === undefined ? { kind: 'save', draft } : { kind: 'save', draft, previous: previous.revision });
    }
  }
</script>

<svelte:window onkeydown={shortcut} />

{#if catalog !== undefined}
  <div bind:this={controls}>
    <ScriptsRow scripts={details} onAdd={() => open('edit')} onEdit={(id) => open('edit', selected(id))} onRun={(id) => open('run', selected(id))} />
  </div>
{:else}
  <Control blocked={busy} onclick={() => void load()}>
    <CodeIcon name="wrench" />
    <span class="details-label">{busy ? 'Loading project scripts…' : 'Project scripts'}</span>
  </Control>
  {#if problem !== ''}<p role="alert">{problem}</p>{/if}
{/if}

<Modal open={dialog !== undefined} title={dialog?.mode === 'run' ? `Run ${dialog.script.name}?` : dialog?.script === undefined ? 'Add project script' : 'Edit project script'} onClose={close}>
  {#if dialog !== undefined}
    <form {id} onsubmit={submit} aria-busy={busy}>
      {#if dialog.mode === 'edit'}
        <Field label="Name">
          {#snippet children(link)}<Input {...link} bind:value={name} disabled={busy} required maxlength={160} />{/snippet}
        </Field>
        <label for={`${id}-command`}>Command</label>
        <textarea id={`${id}-command`} bind:value={command} disabled={busy} required maxlength={4096} spellcheck={false}></textarea>
      {:else}
        <p>Worktree <code>{worktree}</code></p>
        <pre>{dialog.script.command}</pre>
      {/if}
      {#if problem !== ''}<p role="alert">{problem}</p>{/if}
    </form>
  {/if}
  {#snippet footer()}
    {#if dialog?.mode === 'edit' && dialog.script !== undefined}
      {@const script = dialog.script}
      <FormButton tone="ghost" busy={busy} onclick={() => void update({ kind: 'remove', id: script.id, revision: script.revision })}>Remove script</FormButton>
    {/if}
    <FormButton tone="ghost" busy={busy} onclick={close}>Cancel</FormButton>
    {#if uncertain !== undefined}
      {@const session = uncertain}
      <FormButton tone="primary" onclick={() => { close(); onLaunch(thread, worktree, session); }}>Check terminal</FormButton>
    {:else}
      <FormButton type="submit" form={id} tone="primary" busy={busy}>{dialog?.mode === 'run' ? 'Run in terminal' : 'Save script'}</FormButton>
    {/if}
  {/snippet}
</Modal>

<style>
  form { display: grid; gap: var(--space-2); }
  textarea, pre { padding: var(--space-2); border: var(--border-thin) solid var(--border-subtle); border-radius: var(--radius-md); background: var(--surface-sunken); color: var(--text); font: var(--code-text-meta) var(--font-mono); }
  textarea { min-block-size: 5rem; resize: vertical; }
  pre { margin: 0; max-block-size: 14rem; white-space: pre-wrap; overflow: auto; }
  p { margin: 0; overflow-wrap: anywhere; }
  [role='alert'] { color: var(--status-down-text); }
</style>
