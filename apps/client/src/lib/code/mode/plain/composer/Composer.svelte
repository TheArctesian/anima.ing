<script lang="ts">
  import '../../../composer/composer.css';
  import './phone-picker.css';
  import { dropZone } from '../../../composer/attachments/drop';
  import { CAN, cannot } from '../../../composer/draft';
  import Editor from '../../../composer/editor/Editor.svelte';
  import ModelPicker from '../../../composer/picker/ModelPicker.svelte';
  import SendButton from '../../../composer/primary/SendButton.svelte';
  import StopButton from '../../../composer/primary/StopButton.svelte';
  import { enterSends } from '../../../composer/primary/send';
  import type { PlainConversation } from '../chat.svelte';
  import Attach from '../files/Attach.svelte';
  import Files from '../files/Files.svelte';
  import Settings from '../settings/Settings.svelte';

  const { chat, onask }: { chat: PlainConversation; onask: () => void } = $props();
  let editor: Editor | undefined = $state();
  let actions: HTMLDivElement;
  let over = $state(false);
  const held = $derived(chat.pending !== null || chat.cancelling);
  const tip = $derived(chat.canSend ? 'Send'
    : chat.models.length === 0 ? 'No model is available'
      : chat.model === '' ? 'Choose a model first'
        : chat.draft.trim() === '' ? 'Write a message first' : 'This message cannot be sent yet');

  export function focus(): void {
    editor?.focus();
  }

  function send(): void {
    // Send preserves the editor caret. After closing the picker, Enter must not reopen it.
    actions.querySelector<HTMLButtonElement>('button[aria-haspopup="dialog"]:focus')?.blur();
    onask();
  }

  function onKey(event: KeyboardEvent): boolean {
    if (!enterSends({ key: event.key, shift: event.shiftKey, alt: event.altKey, composing: event.isComposing })) return false;
    onask();
    return true;
  }

  function take(files: readonly File[]): boolean {
    if (held || files.length === 0) return false;
    void chat.files.attach(files);
    return true;
  }
</script>

<div class="card" class:over {@attach dropZone({ onOver: (now) => { over = now && !held; }, onFiles: take })}>
  <Files focusMessage={focus} files={chat.files} problem={chat.draftTooLong ? '' : chat.attachmentProblem} disabled={held} />
  <div class="body">
    <!-- A drop goes on to the card's own drop zone, which takes it one time. -->
    <Editor bind:this={editor} bind:value={chat.draft} label="Message" placeholder="Write a message…" disabled={chat.pending !== null}
      {onKey} onFiles={(files, how) => how === 'drop' || take(files)} />
  </div>
  <div class="footer">
    <div class="tools">
      <Attach files={chat.files} disabled={held} />
      <span class="divider" aria-hidden="true"></span>
      <Settings {chat} />
    </div>
    <div class="actions" bind:this={actions}>
      <ModelPicker chatOnly align="end" catalogue={chat.catalogue}
        value={{ provider: chat.cloud ? 'cloud' : 'local', model: chat.model, effort: null, speed: null, toggles: [], mode: '' }}
        can={held ? cannot('Wait for the reply to finish.') : CAN}
        onChange={(next) => { chat.selectModel(next.model); }}
        onAsk={() => { void chat.loadModels(); }} />
      {#if held}
        <StopButton pending={chat.cancelling} onStop={() => { void chat.stop(); }} />
      {:else}
        <SendButton face={{ action: 'send', icon: 'send', label: 'Send', tip, disabled: !chat.canSend }} onPress={send} />
      {/if}
    </div>
  </div>
</div>

<style>
  .card {
    border: var(--border-thin) solid var(--code-composer-line);
    --corner: min(var(--space-5), 22px);
    border-radius: var(--corner);
    background: color-mix(in srgb, var(--accent-tint) 45%, var(--surface-raised));
    box-shadow: var(--elevation-soft);
  }

  .body {
    background: var(--code-composer-surface);
    box-shadow: 0 var(--border-thin) var(--border-subtle);
    border-radius: calc(var(--corner) - var(--border-thin)) calc(var(--corner) - var(--border-thin)) var(--space-3) var(--space-3);
    padding: var(--code-composer-pad-start) var(--code-composer-pad-inline) var(--code-composer-pad-end);
  }

  .card:has(:global([role='textbox']:focus)) {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: calc(var(--border-thin) * -1);
  }

  .over, .over .body {
    border-color: var(--accent);
    background: var(--accent-tint);
  }

  .divider {
    inline-size: var(--border-thin);
    block-size: var(--space-4);
    background: var(--border-subtle);
  }

  .tools {
    display: flex;
    align-items: center;
  }

  .footer {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1);
    align-items: center;
    padding: var(--space-1) var(--space-2);
  }

  @media (any-pointer: coarse), (width < 40rem) {
    .footer {
      --code-control-dense: var(--target-min-touch);
      --code-composer-send: var(--target-min-touch);
      --code-composer-chip: var(--target-min-touch);
      --code-composer-chip-pad: var(--space-1);
      --code-composer-actions-gap: var(--space-1);
    }
  }

  /* Let the picker name ellipsize inside its tooltip wrapper. Send and Stop keep their own space. */
  .actions :global(.root > .anchor),
  .actions :global(.root > .anchor > .chip) {
    min-inline-size: 0;
    max-inline-size: 100%;
  }

  .actions :global(.root > .anchor > .chip) {
    min-inline-size: var(--target-min-touch);
    border-radius: var(--radius-pill);
  }

  @container conversation (width > 416px) and (width >= 15rem) {
    .actions { --code-composer-chip-pad: min(var(--space-3), 12px); }
  }

  .actions :global(.root > .anchor > .chip::after) {
    min-inline-size: var(--target-min-touch);
    min-block-size: var(--target-min-touch);
  }

  @container conversation (width < 30rem) {
    .body {
      --code-composer-pad-start: var(--space-2);
      --code-composer-pad-end: var(--space-2);
    }

    .body :global(.code-editor-page) {
      min-block-size: max(var(--target-min-touch), calc(1lh + var(--code-composer-editor-pad) * 2));
    }
  }

  /* Keep the one-line prompt and its caret aligned when large type leaves little room. */
  @container conversation (width < 12rem) {
    .body { --code-composer-pad-inline: var(--space-1); }
  }

  @container conversation (height < 32rem) {
    .card:has(:global(.files)) {
      --code-composer-pad-inline: var(--space-2);
      --code-composer-pad-start: var(--space-2);
      --code-composer-pad-end: var(--space-1);
    }

    .body { --code-composer-editor-max: min(13rem, 28cqh); }
  }

  .actions :global(.root > .anchor > .chip:not(:hover, [aria-expanded='true'])) {
    background: transparent;
  }

  .actions :global(.send[aria-disabled='true']) {
    background: var(--surface-raised);
  }

  .actions {
    display: flex;
    flex: 1;
    gap: var(--code-composer-actions-gap);
    align-items: center;
    justify-content: space-between;
    min-inline-size: 0;
  }
</style>
