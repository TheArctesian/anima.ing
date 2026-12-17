<script lang="ts">
  import type { Snippet } from 'svelte';
  import CodeIcon from '$lib/code/icons/CodeIcon.svelte';

  import Files from '../../nodes/files/Files.svelte';
  import type { DraftFiles } from '../../nodes/files/selection.svelte';
  interface Props {
    files?: DraftFiles | undefined;
    value: string;
    label: string;
    action: string;
    ready: boolean;
    locked?: boolean;
    expanded?: boolean;
    start?: boolean;
    resume?: boolean;
    placeholder?: string;
    submit: (event: SubmitEvent) => void;
    children?: Snippet;
    leading?: Snippet;
  }

  let { value = $bindable(), label, action, ready, locked = false, expanded = false, start = false, resume = false, placeholder = 'Message', submit, children, leading, files }: Props = $props();
</script>

<form class="composer" class:expanded class:compact={!!files && !expanded} class:with-leading={leading !== undefined} onsubmit={submit}>
  {#if leading}<div class="leading">{@render leading()}</div>{/if}
  <label>
    <span class="sr-only">{label}</span>
    <textarea onpaste={(event) => files?.paste(event)} bind:value rows="1" disabled={locked} {placeholder} aria-label={label}></textarea>
  </label>
  <div class="composer-footer">
    {#if files}<Files draft={files} {locked} inline={!expanded} />{/if}
    <div class="context">{#if children}{@render children()}{/if}</div>
    <button class:start type="submit" disabled={!ready} aria-label={action}>
      {#if start}{resume ? 'Open' : 'Start'}{:else}<span class="sr-only">{action}</span><CodeIcon name="arrow-up" size="md" />{/if}
    </button>
  </div>
</form>

<style>
  .composer {
    display: grid;
    grid-template-columns: minmax(0, 1fr) var(--target-min-touch);
    align-items: end;
    gap: var(--space-2);
    padding: var(--space-2);
    border: var(--border-thin) solid transparent;
    border-radius: var(--space-8);
    background: var(--surface-raised);
    min-inline-size: 0;
  }

  .with-leading:not(.expanded) { grid-template-columns: var(--target-min-touch) minmax(0, 1fr) var(--target-min-touch); }
  .composer.with-leading:not(.expanded) label { grid-column: 2; }
  .composer.with-leading:not(.expanded) button { grid-column: 3; }
  .leading { grid-column: 1; grid-row: 1; }
  .expanded { grid-template-columns: minmax(0, 1fr); padding: var(--space-3); }
  .composer:not(.expanded) label { grid-column: 1; grid-row: 1; }
  .composer:not(.expanded) .composer-footer { display: contents; }
  .composer:not(.expanded) .context { grid-column: 1 / -1; grid-row: 2; }
  .context:empty { display: none; }
  .composer:not(.expanded) button { grid-column: 2; grid-row: 1; }
  .composer.compact { grid-template-columns: var(--target-min-touch) minmax(0, 1fr) var(--target-min-touch); }
  .composer.compact.with-leading { grid-template-columns: repeat(2, var(--target-min-touch)) minmax(0, 1fr) var(--target-min-touch); }
  .composer.compact label { grid-column: -3; }
  .composer.compact textarea { padding-inline: var(--space-1); }
  .composer.compact button { grid-column: -2; }
  .composer.compact .context { grid-row: auto; }
  .composer:focus-within { border-color: var(--focus-ring); }
  label { display: block; min-inline-size: 0; }
  textarea {
    box-sizing: border-box;
    display: block;
    inline-size: 100%;
    min-inline-size: 0;
    min-block-size: var(--target-min-touch);
    max-block-size: 30dvh;
    padding: var(--space-2) var(--space-3);
    border: 0;
    outline: none;
    background: transparent;
    color: var(--text);
    font: inherit;
    font-size: max(1rem, var(--text-lg));
    line-height: var(--leading-relaxed);
    resize: none;
    field-sizing: content;
  }

  textarea::placeholder { color: var(--text-secondary); }
  .composer-footer { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-2); }
  .context { flex: 1; min-inline-size: 0; color: var(--text-secondary); font-size: var(--text-sm); }
  button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-2);
    min-block-size: var(--target-min-touch);
    inline-size: var(--target-min-touch);
    padding: 0;
    border: 0;
    border-radius: var(--radius-pill);
    background: var(--text);
    color: var(--surface-sunken);
    font: inherit;
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
    cursor: pointer;
  }

  .composer-footer:has(.start) .context { flex: 1 0 max-content; max-inline-size: 100%; overflow-wrap: break-word; }
  button.start { margin-inline-start: auto; inline-size: auto; padding-inline: var(--space-5); font-size: var(--text-lg); }
  button:disabled { opacity: var(--opacity-disabled); cursor: default; }
  .sr-only { position: absolute; inline-size: 1px; block-size: 1px; overflow: hidden; clip-path: inset(50%); }
</style>
