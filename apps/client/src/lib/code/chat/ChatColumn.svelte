<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    /** The band of the chat: the shell's ChatHeader. */
    header: Snippet;
    /** A line between the band and the timeline, for a warning of the runner. */
    notice?: Snippet | undefined;
    /** The timeline of the open thread (stage 3), or the state of the column. */
    children: Snippet;
    /** The composer (stage 4). */
    composer?: Snippet | undefined;
    /** What stands over the canvas under the band: the thread's details card. */
    aside?: Snippet | undefined;
    /** The room, in px, that the timeline and the composer leave at their end for an inline card. */
    room?: number;
    changes?: Snippet | undefined;
    terminal?: Snippet | undefined;
    /** The width in px that the person pulled the right panel to; its default is 42% of the row. */
    panelWidth?: number | undefined;
  }

  const { header, notice, children, composer, aside, changes, terminal, room = 0, panelWidth }: Props = $props();
  let changesPanel = $state<HTMLDivElement>();
  let terminalDrawer = $state<HTMLDivElement>();

  export function focusContext(panel: 'terminal' | 'workspace'): void {
    (panel === 'terminal' ? terminalDrawer : changesPanel)?.focus();
  }
</script>

<!--
  The chat column of Code (02 section 4): the band, then the canvas: the timeline that scrolls and the composer at the
  foot, with the thread's details card over its top end (T3 Code's chat canvas).
-->
<section class="chat" aria-label="Thread">
  {@render header()}
  {@render notice?.()}
  <div class="workspace" class:with-changes={changes !== undefined} style:--panel-width={panelWidth === undefined ? undefined : `${panelWidth}px`}>
    <div class="canvas" style:--aside-room="{room}px">
      <div class="body">{@render children()}</div>
      {#if composer}<div class="composer">{@render composer()}</div>{/if}
      {@render aside?.()}
      {#if terminal}<div class="terminal" role="group" aria-label="Terminal context" tabindex="-1" bind:this={terminalDrawer}>{@render terminal()}</div>{/if}
    </div>
    {#if changes}<div class="changes" role="group" aria-label="Workspace context" tabindex="-1" bind:this={changesPanel}>{@render changes()}</div>{/if}
  </div>
</section>

<style>
  .chat {
    display: flex;
    flex-direction: column;
    min-inline-size: 0;
    min-block-size: 0;
    background: var(--surface-base);
    container: code-workspace / inline-size;
  }

  .workspace {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    grid-template-rows: minmax(0, 1fr);
    flex: 1;
    min-block-size: 0;
  }

  .with-changes .canvas {
    grid-area: canvas;
  }

  .with-changes {
    grid-template: "canvas changes" minmax(0, 1fr) / minmax(0, 1fr) minmax(18rem, min(var(--panel-width, 42%), 70%));
  }

  .changes {
    grid-area: changes;
    min-inline-size: 0;
    min-block-size: 0;
    overflow: hidden;
  }

  /* The separator measures the inner panel. Keep its full requested width available to the tabs. */
  @container code-workspace (width > 46rem) {
    .with-changes .canvas {
      border-inline-end: var(--border-thin) solid var(--border-subtle);
    }
  }

  @container code-workspace (max-width: 46rem) {
    .with-changes {
      grid-template: "canvas" minmax(0, 1fr) "changes" minmax(0, 44%) / minmax(0, 1fr);
    }

    /* Leave space for source lines below the touch-sized range controls. */
    .with-changes:has(:global([data-file-range])) {
      grid-template-rows: minmax(0, 1fr) minmax(0, clamp(44%, 26rem, 60%));
    }

    .changes {
      border-block-start: var(--border-thin) solid var(--border-subtle);
    }
  }

  .canvas {
    position: relative;
    display: flex;
    flex: 1;
    flex-direction: column;
    min-block-size: 0;
  }

  /* The lanes are centred in what the card leaves, so they end 32 px before it (T3 moves the lane, not the card). */
  .body {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-block-size: 0;
    padding-inline-end: var(--aside-room);
    overflow: hidden;
    transition: padding-inline-end var(--spring-default);
  }

  .terminal {
    flex: none;
    block-size: min(18rem, 40%);
    min-block-size: 0;
    border-block-start: var(--border-thin) solid var(--border-subtle);
  }

  .composer {
    flex: none;
    padding-inline-end: var(--aside-room);
    transition: padding-inline-end var(--spring-default);
  }
  /* At large text sizes the draft can crowd out every match. Keep it mounted while finding. */
  @container code-workspace (width < 22rem) {
    .composer:has(+ :global([data-thread-find])) { display: none; }
  }

  @media (height < 54rem) {
    @container code-workspace (width < 18rem) {
      .canvas { --return-gap: calc(var(--space-1) / 2); }
      .body {
        --code-timeline-gutter: var(--return-gap);
        --code-timeline-spacer: var(--return-gap);
        --code-timeline-row-gap: var(--return-gap);
        --code-timeline-end-offset: var(--return-gap);
      }
    }
  }
</style>
