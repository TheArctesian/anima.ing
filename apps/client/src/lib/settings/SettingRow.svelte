<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    label: string | Snippet;
    for?: string;
    /** Give its element the class `hint`. */
    hint?: Snippet;
    children: Snippet;
    /** Give its element `role="alert"`. It keeps one line while empty (MOT-007). */
    message?: Snippet;
    /** How the row's last save went (D17, `SaveMark`). */
    status?: Snippet;
    /** A control column wide enough for a name or an address (D17). */
    wide?: boolean;
    stacked?: boolean;
  }

  const { label, for: control, hint, children, message, status, wide = false, stacked = false }: Props = $props();
</script>

<div class="row" class:wide class:stacked>
  <div class="line">
    <div class="text">
      <span class="head">
        {#if typeof label !== 'string'}
          {@render label()}
        {:else if control === undefined}
          <span class="name">{label}</span>
        {:else}
          <label class="name" for={control}>{label}</label>
        {/if}
        {@render status?.()}
      </span>
      {@render hint?.()}
    </div>
    <div class="control">{@render children()}</div>
  </div>
  {@render message?.()}
</div>

<style>
  .row {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    padding: var(--space-4) 0;
    border-block-start: var(--border-thin) solid var(--border-subtle);
  }

  .line {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    gap: var(--space-2) var(--space-6);
    align-items: center;
  }

  .text {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    min-inline-size: 0;
  }

  .control {
    display: flex;
    align-items: center;
    justify-content: end;
    gap: var(--space-2);
  }

  /* The controls of every row share one look and one height, so the rows line up (SET-001). */
  .control :global(:is(select, input)) {
    box-sizing: border-box;
    block-size: var(--space-8);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-control);
    background-color: var(--surface-base);
    color: var(--text);
    font: inherit;
    font-size: var(--text-md);
  }

  .control :global(select) {
    padding: 0 var(--select-chevron-room) 0 var(--space-2);
  }

  .control :global(input) {
    inline-size: calc(var(--space-8) * 2.5);
    padding: 0 var(--space-2);
    text-align: end;
  }

  .control :global(:is(select, input):focus-visible) {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-focus);
  }

  .control :global(input[aria-invalid='true']) {
    border-color: var(--status-down);
  }

  .wide .line {
    grid-template-columns: minmax(0, 1fr) minmax(0, calc(var(--space-16) * 4.75));
  }

  .wide .control > :global(*) {
    flex: 1;
  }

  .wide .control :global(:is(input, select)) {
    inline-size: 100%;
    text-align: start;
  }

  .stacked .line {
    grid-template-columns: minmax(0, 1fr);
  }

  .stacked .control {
    display: block;
  }

  .head {
    display: flex;
    align-items: baseline;
    flex-wrap: wrap;
    min-inline-size: 0;
  }

  /* The name's line is reserved from tokens, so a font load cannot move the row (MOT-007). */
  .name {
    min-block-size: calc(var(--text-md) * var(--leading-tight));
    font-size: var(--text-md);
    font-weight: var(--weight-medium);
    line-height: var(--leading-tight);
  }

  .text > :global(.hint) {
    margin: 0;
    min-block-size: calc(var(--text-sm) * var(--leading-tight));
    color: var(--text-secondary);
    font-size: var(--text-sm);
    line-height: var(--leading-normal);
  }

  /* One line is kept for the message, so its arrival moves nothing below (MOT-007, MV-005).
     --status-down text is 3.05:1 (MAT-005 needs 4.5:1), so a bar marks the error. */
  .row > :global([role='alert']) {
    margin: 0;
    min-block-size: calc(var(--text-sm) * var(--leading-tight));
    padding-inline-start: var(--space-2);
    border-inline-start: var(--border-focus) solid transparent;
    font-size: var(--text-sm);
    line-height: var(--leading-tight);
  }

  .row > :global([role='alert']:not(:empty)) {
    border-inline-start-color: var(--status-down);
  }

  @media (pointer: coarse), (max-width: 767.98px) {
    /* Reserve room for the touch target without enlarging the switch track. */
    .control:has(> :global(button[role="switch"])) {
      min-block-size: var(--target-min-touch);
      min-inline-size: var(--target-min-touch);
    }

    .control > :global(button[role="switch"]::before) {
      content: '';
      position: absolute;
      inset: 50% auto auto 50%;
      translate: -50% -50%;
      min-inline-size: max(100%, var(--target-min-touch));
      min-block-size: max(100%, var(--target-min-touch));
    }
  }

  @media (max-width: 767.98px) {
    .line,
    .wide .line {
      grid-template-columns: minmax(0, 1fr);
    }

    .control {
      justify-content: start;
      flex-wrap: wrap;
      min-inline-size: 0;
    }

    .control :global(select) {
      max-inline-size: 100%;
    }
  }

  @container (max-inline-size: 28rem) {
    .line,
    .wide .line {
      grid-template-columns: minmax(0, 1fr);
    }

    .control {
      justify-content: start;
      flex-wrap: wrap;
      min-inline-size: 0;
    }

    .control :global(select) {
      max-inline-size: 100%;
    }
  }
</style>
