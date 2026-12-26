<script lang="ts">
  import { tick } from 'svelte';
  import SaveMark from '$lib/forms/feedback/SaveMark.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Icon from '$lib/icons/Icon.svelte';
  import type { HubResult } from '$lib/hub/hub';
  import type { SaveMark as Mark } from '../draft.svelte';

  /** What was typed: a password, or a private key with its passphrase. */
  export interface TypedSecret {
    readonly password: string;
    readonly privateKey: string;
    readonly passphrase: string;
  }

  interface Props {
    /** "Password" or "Private key". */
    label: string;
    /** The field's id, such as `device-rdp-password`. */
    id: string;
    kind: 'password' | 'key';
    /** K1 `credentialStored`: the client never receives the secret itself (D-4, DEV-011). */
    stored: boolean;
    /** The sentence shown in place of the buttons while the hub cannot store one, such as with the protocol off. */
    unavailable: string | null;
    mark: Mark | undefined;
    /** Stores the typed secret; answers null, or why it was not stored. */
    onSave: (secret: TypedSecret) => Promise<string | null>;
    /** Without it there is no Remove (D-4). */
    onRemove?: (() => Promise<HubResult<unknown>>) | undefined;
  }

  const { label, id, kind, stored, unavailable, mark, onSave, onRemove }: Props = $props();
  let row = $state<HTMLDivElement>();
  let editor = $state<HTMLDivElement>();
  let editing = $state(false);
  let saving = $state<HTMLDivElement>();
  let removing = $state(false);
  const busy = $derived(removing || saving !== undefined || mark === 'saving');
  const submitted = $derived(saving !== undefined && saving === editor);
  let problem = $state<string | null>(null);
  let typed = $state<TypedSecret>({ password: '', privateKey: '', passphrase: '' });
  const noun = $derived(kind === 'key' ? 'key' : 'password');

  // A late refusal belongs to the editor that submitted it, never to a new draft.
  const shownMark = $derived(mark === 'refused' && problem === null ? undefined : mark);
  const description = $derived(problem === null ? undefined : id + '-problem');

  function forget(): void {
    typed = { password: '', privateKey: '', passphrase: '' };
  }

  async function edit(): Promise<void> {
    problem = null;
    editing = true;
    await tick();
    document.getElementById(id)?.focus();
  }

  async function closeEditor(): Promise<void> {
    const restore = editor?.contains(document.activeElement);
    forget();
    problem = null;
    editing = false;
    await tick();
    if (restore && document.activeElement === document.body) row?.querySelector<HTMLButtonElement>('[data-edit-secret]')?.focus();
  }

  /** D17: the one setting saved on purpose. A refused secret stays typed, with the hub's reason (never the secret). */
  async function save(): Promise<void> {
    if (busy || !editor) return;
    const started = editor;
    saving = started;
    const error = await onSave({ ...typed });
    saving = undefined;
    // Cancel may have closed this editor and opened another while saving.
    if (started !== editor) return;
    problem = error;
    if (problem === null) return closeEditor();
    await tick();
    if (started === editor && editor?.contains(document.activeElement)) {
      editor.querySelector('.problem')?.scrollIntoView?.({ block: 'nearest', inline: 'nearest' });
    }
  }

  async function remove(): Promise<void> {
    if (busy || onRemove === undefined) return;
    const restore = row?.contains(document.activeElement);
    removing = true;
    const result = await onRemove();
    removing = false;
    problem = result.ok ? null : result.error.message;
    await tick();
    if (result.ok && restore && document.activeElement === document.body) row?.querySelector<HTMLButtonElement>('[data-edit-secret]')?.focus();
  }
</script>

<div class="secret" bind:this={row}>
  <span class="label"><label for={editing ? id : undefined}>{label}</label><SaveMark mark={shownMark} /></span>
  {#if editing}
    <div class="edit" bind:this={editor}>
      {#if kind === 'key'}
        <textarea {id} readonly={submitted} aria-describedby={description} rows="5" spellcheck="false" autocomplete="new-password" placeholder="-----BEGIN OPENSSH PRIVATE KEY-----" bind:value={typed.privateKey}></textarea>
        <input id="{id}-passphrase" type="password" autocomplete="new-password" placeholder="Key passphrase (optional)" aria-label="Key passphrase" readonly={submitted} aria-describedby={description} bind:value={typed.passphrase} />
      {:else}
        <input
          {id}
          type="password"
          autocomplete="new-password"
          readonly={submitted}
          aria-describedby={description}
          placeholder="New password"
          bind:value={typed.password}
          onkeydown={(event) => {
            if (event.key === 'Enter' && !event.isComposing && event.keyCode !== 229) {
              event.preventDefault();
              void save();
            }
          }}
        />
      {/if}
      <p id="{id}-problem" class="problem" role="alert">{problem ?? ''}</p>
      <span class="buttons">
        <FormButton size="sm" tone="primary" busy={busy} onclick={() => void save()}>Save {noun}</FormButton>
        <FormButton size="sm" tone="ghost" onclick={() => void closeEditor()}>Cancel</FormButton>
      </span>
    </div>
  {:else}
    <div class="stored">
      {#if stored}
        <span class="state"><Icon name="carbon:locked" size="sm" />Stored</span>
        <span class="quiet">in the hub, encrypted</span>
      {:else}
        <span class="quiet">Not stored</span>
      {/if}
      <span class="grow"></span>
      {#if unavailable !== null}
        <span class="quiet">{unavailable}</span>
      {:else}
        <FormButton size="sm" data-edit-secret aria-disabled={removing} onclick={() => void edit()}>{stored ? 'Replace' : `Add ${noun}`}</FormButton>
        {#if stored && onRemove !== undefined}
          <FormButton size="sm" tone="ghost" busy={busy} onclick={() => void remove()}>Remove</FormButton>
        {/if}
      {/if}
    </div>
    <p class="problem" role="alert">{problem ?? ''}</p>
  {/if}
</div>

<style>
  .secret {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    grid-column: 1 / -1;
    min-inline-size: 0;
  }

  .label {
    display: flex;
    align-items: baseline;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .stored {
    box-sizing: border-box;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) var(--space-3);
    min-block-size: var(--control-md);
    padding: var(--border-focus) var(--space-1) var(--border-focus) var(--space-3);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-md);
    font-size: var(--text-sm);
  }

  .state {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    color: var(--status-up-text);
  }

  .quiet {
    color: var(--text-tertiary);
  }

  .grow {
    flex: 1;
  }

  .edit {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  .edit input,
  .edit textarea {
    box-sizing: border-box;
    flex: 1 1 calc(var(--space-16) * 3);
    min-inline-size: 0;
    padding: var(--space-1) var(--space-3);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-md);
    background: var(--surface-base);
    color: var(--text);
    font: inherit;
  }

  .edit input {
    block-size: var(--control-md);
  }

  .edit textarea {
    flex-basis: 100%;
    font-family: var(--font-mono);
    font-size: var(--text-sm);
  }

  .edit :is(input, textarea):focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-thin);
  }

  .buttons {
    flex-wrap: wrap;
    display: inline-flex;
    gap: var(--space-2);
  }

  /* --status-down text is 3.05:1, so the words stay --text and a bar marks the problem (MAT-005). */
  .edit :is(input, textarea)[aria-describedby] {
    border-color: var(--status-down);
  }

  .problem {
    scroll-margin-block-start: var(--space-3);
    scroll-margin-block-end: calc(var(--space-3) + var(--phone-bar-block-size, 0px));
    flex-basis: 100%;
    overflow-wrap: anywhere;
    margin: 0;
    padding-inline-start: var(--space-2);
    border-inline-start: var(--border-focus) solid transparent;
    font-size: var(--text-sm);
  }

  .problem:not(:empty) {
    border-inline-start-color: var(--status-down);
  }

  .problem:empty {
    display: none;
  }

  @media (max-width: 767.98px), (pointer: coarse) {
    .secret :global(button), .edit input {
      max-inline-size: 100%;
      min-block-size: var(--target-min-touch);
      white-space: normal;
    }
  }
</style>
