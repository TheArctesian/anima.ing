<script lang="ts">
  import type { Snippet } from 'svelte';
  import { asset } from '$app/paths';

  const { children }: { children: Snippet } = $props();
</script>

<!--
  The first run (NAV-009, FRN-001), after Linear's sign-in: one narrow column on the bare ground, the mark above a short
  heading, one filled button a screen. Every step uses this one shell, so the screens read as one flow.
-->
<div class="screen">
  <div class="panel">
    <img class="mark" src={asset('/logo.png')} alt="" width="32" height="32" />
    {@render children()}
  </div>
</div>

<style>
  /* Centred both ways in the window (operator, 2026-12-04). */
  .screen {
    box-sizing: border-box;
    display: grid;
    justify-items: center;
    align-items: center;
    min-block-size: calc(100svh - var(--safe-block-start) - var(--safe-block-end));
    padding: var(--space-8) var(--space-4);
  }

  .panel {
    box-sizing: border-box;
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-4);
    inline-size: min(100%, calc(var(--space-16) * 6));
    text-align: center;
  }

  /* What a person types stays at the start of its field. */
  .panel :global(:is(input, textarea, label, dl, .field)) {
    text-align: start;
  }

  .mark {
    justify-self: center;
    border-radius: var(--radius-control);
    box-shadow: 0 0 0 var(--space-2) var(--accent-tint);
    margin-block-end: var(--space-2);
    inline-size: var(--space-8);
    block-size: var(--space-8);
  }

  /* A field's error has its line before it shows, so the form below does not move when it does (MOT-007). */
  .panel :global(.field [role='alert']) {
    min-block-size: calc(var(--text-sm) * var(--leading-normal));
  }

  /* One heading size for every step. No weight of its own beyond one element, so a page's own heading rule wins. */
  :where(.panel) :global(h1) {
    margin: 0;
    font-size: var(--text-2xl);
    font-weight: var(--weight-medium);
    line-height: var(--leading-tight);
    overflow-wrap: anywhere;
  }

  @media (max-width: 767.98px) {
    .screen {
      padding: var(--space-6) var(--space-5);
    }
  }

  /* Keep Joining actions in the flow below any error, even at large text sizes. */
  @media (max-width: 767.98px) {
    .panel:has(:global([data-join] .joining)) {
      align-self: stretch;
      grid-template-rows: auto 1fr;
    }
  }

  /* Give the invite correction and Back space between the system bars. */
  @media (max-width: 767.98px) and (max-height: 42rem) {
    .screen:has(:global([data-join])) {
      padding-block: var(--space-3);
    }

    .panel:has(:global([data-join] .joining)) {
      grid-template-rows: 1fr;
    }

    .panel:has(:global([data-join])) .mark {
      display: none;
    }
  }
</style>
