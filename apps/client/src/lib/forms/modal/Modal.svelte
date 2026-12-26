<script lang="ts">
  import { usePage } from '$lib/page/workspace/context';
  const panelPage = usePage();
  import type { Snippet } from 'svelte';
  import type { IconName } from '$lib/icons/icons';
  import { coverWhile } from '$lib/overlay/overlay.svelte';
  import { fade, modal } from '$lib/motion/roles/transitions';
  import { edgeFade } from '$lib/scroll/edges';
  import { offerFooter } from './footer';
  import { initialFocusIn, trapTab } from './focus';
  import { takeOpener, watchClicks } from './opener';
  import ModalTitle from './ModalTitle.svelte';
  import { openDialog, type OpenDialog } from './stack';

  interface Props {
    open: boolean;
    /** Let a long title and footer fit narrow screens without shrinking the touch controls. */
    reflow?: boolean;
    title: string;
    /** Called for Escape and for a click on the scrim; the owner sets `open` to false. */
    onClose: () => void;
    /** `form` has a fixed block size, so its edge never moves while sections open and close. `screen` takes most of the window, as a full view in a dialog (AU-14). A guide keeps its instructions keyboard-scrollable between the title and actions. */
    size?: 'content' | 'form' | 'screen' | 'guide';
    warning?: boolean;
    describedBy?: string;
    closeOnScrim?: boolean;
    returnTo?: () => HTMLElement | undefined;
    /** The surface's width in steps of `--space-16` (a `content` surface is 8 wide). */
    width?: number;
    preset?: 'sm' | 'md' | 'lg';
    /** Secondary first, primary last; wins over a form's own footer. */
    footer?: Snippet;
    /** Controls on the title row, between the title and the close button. */
    headerActions?: Snippet;
    lowered?: boolean;
    centered?: boolean;
    icon?: IconName;
    dismissible?: boolean;
    /** Solid, not frosted: for a dialog that can open over a live remote display (MAT-008). */
    solid?: boolean;
    children: Snippet;
  }

  const { open: requested, reflow = false, title, onClose, size = 'content', warning = false, describedBy, closeOnScrim = true, returnTo, width = 8, preset, footer, headerActions, lowered = false, centered = false, icon, dismissible = false, solid = false, children }: Props = $props();
  const open = $derived(requested && panelPage.active);
  const PRESET_WIDTH = { sm: 6, md: 8, lg: 12 } as const;
  const span = $derived(preset === undefined ? width : PRESET_WIDTH[preset]);
  const titleId = $props.id();
  /** A touch screen: the dialog takes the focus itself, so iOS opens no menu or keyboard unasked. */
  const touch = typeof matchMedia === 'function' && matchMedia('(pointer: coarse)').matches;
  coverWhile(() => open);

  /** Each showing is its own entry, so a replaced form removes only its own actions; raw, as a deep proxy never equals its value. */
  let shown = $state.raw<{ readonly actions: Snippet }>();
  /** The same entry, kept plain: a teardown reads `$state` as it was before, so it would find its own entry still shown. */
  let latest: { readonly actions: Snippet } | undefined;
  offerFooter({
    show: (actions) => {
      const entry = { actions };
      latest = entry;
      shown = entry;
      return () => {
        if (latest !== entry) return;
        latest = undefined;
        shown = undefined;
      };
    },
  });

  // The click that opens the dialog comes before `open`, so clicks are watched while it is closed too.
  $effect(watchClicks);

  let surface: HTMLElement | undefined = $state();
  let stacked: OpenDialog | undefined;

  /** Reads the opener before the dialog is in the DOM; focus returns to it only once the dialog leaves the stack. */
  $effect.pre(() => {
    if (!open) return;
    const entry = openDialog();
    stacked = entry;
    const opener = takeOpener(document.activeElement);
    return () => {
      entry.close();
      (returnTo?.() ?? opener)?.focus();
    };
  });

  function keydown(event: KeyboardEvent, dialog: HTMLElement): void {
    if (event.key === 'Escape') {
      event.preventDefault();
      event.stopPropagation();
      onClose();
    } else if (trapTab(event, dialog)) {
      event.stopPropagation();
    }
  }

  $effect(() => {
    const dialog = surface;
    const entry = stacked;
    if (!open || dialog === undefined || entry === undefined) return;
    initialFocusIn(dialog, touch).focus();
    const outside = (event: KeyboardEvent) => {
      // Svelte delegates onkeydown to the document: a key a dialog's surface already handled is not handled twice.
      if (event.defaultPrevented) return;
      if (!dialog.contains(event.target as Node | null) && entry.isTopmost()) keydown(event, dialog);
    };
    const pullBack = (event: FocusEvent) => {
      if (!dialog.contains(event.target as Node | null) && entry.isTopmost()) initialFocusIn(dialog, touch).focus();
    };
    document.addEventListener('keydown', outside);
    document.addEventListener('focusin', pullBack);
    return () => {
      document.removeEventListener('keydown', outside);
      document.removeEventListener('focusin', pullBack);
    };
  });

  /** A dialog opened inside another is not clipped by the outer surface, a containing block for fixed children. */
  function toBody(root: HTMLElement): () => void {
    const focused = document.activeElement;
    document.body.append(root);
    // Moving a node drops focus from it.
    if (focused instanceof HTMLElement && root.contains(focused)) focused.focus();
    return () => {
      root.remove();
    };
  }
</script>

{#if open}
  <div class="portal" {@attach toBody}>
    <div class="scrim" transition:fade|global>
      <div class="shade"></div>
    </div>
    <div
      class="frame"
      role="presentation"
      data-form-reflow={reflow || undefined}
      class:lowered
      class:centered
      class:screened={size === 'screen'}
      onmousedown={(event) => {
        // A press on the scrim keeps the focus where it is, so Tab and Escape still reach the dialog.
        if (event.target === event.currentTarget) event.preventDefault();
      }}
      onpointerdown={(event) => {
        if (closeOnScrim && event.target === event.currentTarget) onClose();
      }}
    >
      <div
        class="surface frosted-host"
        class:guide={size === 'guide'}
        class:form={size === 'form'}
        class:screen={size === 'screen'}
        class:warning
        role={warning ? 'alertdialog' : 'dialog'}
        aria-modal="true"
        aria-labelledby={titleId}
        aria-describedby={describedBy}
        tabindex="-1"
        transition:modal|global
        bind:this={surface}
        style:--modal-width={span}
        onkeydown={(event) => {
          keydown(event, event.currentTarget);
        }}
      >
        <!-- The glass sits behind the content, not on the surface: a backdrop filter would make the surface the containing block of a fixed HelpTip (MAT-010). -->
        <div class="glass-layer material-overlay" data-solid={solid || undefined} aria-hidden="true"></div>
        <ModalTitle id={titleId} {title} {warning} {icon} {dismissible} {onClose} actions={headerActions} />
        <div class="body" role={size === 'guide' ? 'region' : undefined} aria-label={size === 'guide' ? 'Instructions' : undefined} {@attach node => edgeFade(node, size === 'guide')}>
          {@render children()}
        </div>
        {#if footer}
          <div class="footer actions">{@render footer()}</div>
        {:else if shown}
          <div class="footer">{@render shown.actions()}</div>
        {/if}
      </div>
    </div>
  </div>
{/if}

<style>
  .scrim,
  .frame {
    position: fixed;
    inset: 0;
    z-index: var(--layer-modal);
  }

  .shade {
    block-size: 100%;
    background: var(--scrim);
  }

  /* The surface's top is fixed, so an opening section never moves the clicked control (MOT-007). */
  .frame {
    display: grid;
    /* One row of the window's height, not of the surface's content, so `100%` below is the window. */
    grid-template-rows: minmax(0, 1fr);
    /* One column of the window's width: a wide content never makes the surface wider than the window. */
    grid-template-columns: minmax(0, 1fr);
    justify-items: center;
    align-items: start;
    --dialog-gutter: var(--space-4);
    padding-block: calc(var(--safe-block-start) + var(--dialog-gutter)) calc(var(--safe-block-end) + var(--space-4));
    padding-inline: calc(var(--safe-inline-start) + var(--space-4)) calc(var(--safe-inline-end) + var(--space-4));
  }

  .lowered {
    --dialog-gutter: var(--space-16);
  }

  .centered {
    align-items: center;
  }

  .surface {
    position: relative;
    box-sizing: border-box;
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    inline-size: min(100%, calc(var(--space-16) * var(--modal-width)));
    max-block-size: 100%;
    padding: var(--space-5);
    border-radius: var(--radius-panel);
    box-shadow: var(--elevation-3);
    color: var(--text);
    /* Keeps the glass layer's negative stacking inside the surface. */
    isolation: isolate;
  }

  .warning {
    border-block-start: var(--border-focus) solid var(--status-warning);
  }

  /* Most of the window: the gutter of the frame is 5 % on each side, so the surface is 90 % wide and high (AU-14). */
  .screened {
    padding-block: calc(var(--safe-block-start) + 5vh) calc(var(--safe-block-end) + 5vh);
    padding-inline: calc(var(--safe-inline-start) + 5vw) calc(var(--safe-inline-end) + 5vw);
  }

  .screen {
    inline-size: 100%;
    block-size: 100%;
  }

  /* On a phone the dialog is the whole screen (AU-14). */
  @media (max-width: 767.98px) {
    .screened {
      padding: 0;
    }

    .screen {
      border-radius: 0;
    }
  }

  .form {
    block-size: min(100%, calc(var(--space-16) * 12));
  }

  /* The scroll container for a section's FLIP (5.7.3 Disclosure); no scroll anchoring, so the clicked control stays put. */
  .body {
    display: flex;
    flex: 1 1 auto;
    flex-direction: column;
    gap: var(--space-3);
    min-block-size: 0;
    margin: calc(-1 * var(--space-1)) calc(-1 * var(--space-5));
    padding: var(--space-1) var(--space-5);
    overflow-y: auto;
    overflow-anchor: none;
  }

  /* A short fade where the body scrolls, not a line (MAT-003, MAT-004). */
  .body:global([data-more-below]) {
    mask-image: linear-gradient(to bottom, var(--text) calc(100% - var(--space-6)), transparent);
  }

  .body:global([data-more-above]) {
    mask-image: linear-gradient(to top, var(--text) calc(100% - var(--space-6)), transparent);
  }

  .body:global([data-more-above][data-more-below]) {
    mask-image: linear-gradient(to bottom, transparent, var(--text) var(--space-6), var(--text) calc(100% - var(--space-6)), transparent);
  }

  [data-form-reflow] > .surface > :global(h2) { overflow-wrap: anywhere; }

  @media (max-width: 36rem), (max-height: 28rem) {
    .frame[data-form-reflow] {
      padding-block: var(--safe-block-start) var(--safe-block-end);
      padding-inline: max(var(--safe-inline-start), 2vw) max(var(--safe-inline-end), 2vw);
    }

    [data-form-reflow] > .surface {
      padding: var(--space-3);
      gap: var(--space-2);
    }

    [data-form-reflow] > .surface > .body {
      margin-inline: calc(-1 * var(--space-3));
      padding-inline: var(--space-3);
    }

    [data-form-reflow] > .surface > :global(.mark:not(.caution)) { display: none; }
    [data-form-reflow] > .surface > :global(h2.marked:has(+ .mark:not(.caution))) { padding-inline-start: 0; }
    [data-form-reflow] > .surface > .actions { flex-wrap: wrap; }
    [data-form-reflow] > .surface > .actions > :global(button) { flex: 1 1 auto; }
  }

  /* Below the body and outside it, so the actions never scroll, never move and never cover a field. */
  .footer {
    flex: none;
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    gap: var(--space-2);
  }

  /* A scrollbar that comes and goes as sections open does not change the width of the fields. */
  .form .body {
    scrollbar-gutter: stable;
  }

  .guide > :global(h2) {
    flex: none;
    overflow-wrap: anywhere;
  }

  .guide .body:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: calc(-1 * var(--border-focus));
  }

  @media (max-width: 36rem), (max-height: 28rem) {
    .guide {
      padding: var(--space-3);
      gap: var(--space-2);
    }

    .guide > :global(h2) {
      min-block-size: var(--target-min-touch);
      padding-inline-end: max(var(--target-min-touch), var(--space-10));
    }

    .guide .body {
      margin-inline: calc(-1 * var(--space-3));
      padding-inline: var(--space-3);
    }

    .guide :global([data-dismiss]) {
      inset-block-start: var(--space-2);
      inset-inline-end: var(--space-2);
      min-inline-size: var(--target-min-touch);
      min-block-size: var(--target-min-touch);
    }

    .guide .actions {
      flex-wrap: wrap;
    }

    .guide .actions :global(button) {
      min-block-size: var(--target-min-touch);
      block-size: auto;
      padding-block: var(--space-1);
      max-inline-size: 100%;
      white-space: normal;
    }
  }

  .surface:focus {
    outline: none;
  }
</style>
