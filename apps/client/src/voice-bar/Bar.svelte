<script lang="ts">
  import Icon from '$lib/icons/Icon.svelte';
  import { wave } from './wave';

  /** As the shell writes it (`Line` in `voice/bar.rs`). */
  interface Line {
    readonly kind: 'live' | 'work' | 'heard' | 'bad';
    readonly text: string;
    readonly detail: string;
  }

  const BARS = Array.from({ length: 12 }, (_, index) => index);

  let line = $state.raw<Line | null>(null);

  export function show(next: Line): void {
    line = next;
  }

  /** The shell reads the address and never opens it. */
  function tell(button: 'stop' | 'dismiss'): void {
    location.href = `anima-voice:${button}`;
  }
</script>

{#if line !== null}
  <main aria-live="polite">
    {#if line.kind === 'live'}
      <span class="dot"></span>
    {:else}
      <span class={line.kind}><Icon name={line.kind === 'bad' ? 'carbon:warning-alt' : 'carbon:microphone'} size="sm" /></span>
    {/if}
    <span class="where">This Mac</span>
    <span class="text" title={line.text}><span>{line.text}</span>{#if line.detail !== ''}<small>{line.detail}</small>{/if}</span>
    {#if line.kind === 'live'}
      <span class="wave" aria-hidden="true" {@attach wave}>{#each BARS as bar (bar)}<i></i>{/each}</span>
    {/if}
    {#if line.kind === 'live' || line.kind === 'work'}
      <button type="button" onclick={() => { tell('stop'); }}>Stop<kbd>Esc</kbd></button>
    {:else}
      <button type="button" class="dismiss" aria-label="Dismiss" onclick={() => { tell('dismiss'); }}><Icon name="carbon:close" size="sm" /></button>
    {/if}
  </main>
{/if}

<style>
  main {
    box-sizing: border-box;
    display: flex;
    align-items: center;
    gap: var(--space-3);
    block-size: 100vh;
    padding: var(--space-2) var(--space-2) var(--space-2) var(--space-4);
    border: var(--border-thin) solid var(--border-strong);
  }

  .dot {
    flex: none;
    inline-size: var(--space-2);
    block-size: var(--space-2);
    border-radius: var(--radius-pill);
    background: var(--status-down);
  }

  .bad {
    color: var(--status-warning);
  }

  .where {
    padding-inline-end: var(--space-3);
    border-inline-end: var(--border-thin) solid var(--border-strong);
    color: var(--text-secondary);
    font-size: var(--text-sm);
    white-space: nowrap;
  }

  .text {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-inline-size: 0;
  }

  .text > * {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  small {
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .wave {
    display: inline-flex;
    gap: 2px;
    align-items: center;
    block-size: var(--space-4);
  }

  .wave i {
    inline-size: 2px;
    block-size: 100%;
    border-radius: var(--radius-pill);
    background: var(--text);
    transform: scaleY(0.5);
  }

  button {
    display: inline-flex;
    flex: none;
    align-items: center;
    gap: var(--space-2);
    min-block-size: var(--space-8);
    padding: 0 var(--space-3);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-md);
    background: transparent;
    color: var(--text);
    font: inherit;
  }

  button:hover {
    background: var(--surface-hover);
  }

  .dismiss {
    padding: 0 var(--space-2);
    border-color: transparent;
    color: var(--text-secondary);
  }

  kbd {
    padding: 0 var(--space-1);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-sm);
    font-family: var(--font-mono);
    font-size: var(--text-sm);
  }
</style>
