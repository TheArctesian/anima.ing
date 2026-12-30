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

  // A warning or a stacked toolbar can leave less than a line above the keyboard.
  function followKeyboard(field: HTMLTextAreaElement) {
    const thread = field.closest('.mobile-code > .conversation:not(.embedded)');
    if (!thread || !field.form || typeof ResizeObserver === 'undefined') return;
    const fit = () => {
      if (field !== document.activeElement || !document.documentElement.hasAttribute('data-keyboard')) return;
      const form = field.form;
      if (!form) return;
      const hidden = form.getBoundingClientRect().bottom - thread.getBoundingClientRect().bottom;
      if (hidden > 0) thread.scrollTop += hidden;
    };
    const observer = new ResizeObserver(fit);
    // A late interruption moves the form without resizing it or the viewport.
    const notices = new MutationObserver(records => {
      for (const record of records) {
        if (Array.from(record.addedNodes).some(node => node instanceof Element && node.matches('.reconnect'))) {
          fit();
          return;
        }
      }
    });
    notices.observe(thread, { childList: true });
    // Refocusing can restore an old scroll position after the keyboard resizes.
    // Reuse the edit guard so the next manual scroll always wins.
    field.addEventListener('focus', revealEnd);
    observer.observe(thread);
    observer.observe(field.form);
    return () => {
      field.removeEventListener('focus', revealEnd);
      notices.disconnect();
      observer.disconnect();
    };
  }

  // A browser can expose the caret while clipping the last line and its padding at large text sizes.
  function showLastLine(event: KeyboardEvent): void {
    if (!expanded || event.isComposing || !['End', 'ArrowRight', 'ArrowDown'].includes(event.key)) return;
    const field = event.currentTarget;
    if (field instanceof HTMLTextAreaElement && field.selectionStart === field.value.length) {
      field.scrollTop = field.scrollHeight;
    }
  }

  // Chromium can reset a one-line textarea to its first row after a wrapped edit.
  function editingLastLine(field: HTMLTextAreaElement, caret: number): boolean {
    return caret === field.selectionEnd && document.documentElement.hasAttribute('data-keyboard') &&
      !field.value.includes('\n', caret);
  }

  function revealEnd(event: Event): void {
    const field = event.currentTarget;
    if (expanded || !(field instanceof HTMLTextAreaElement) || (event instanceof InputEvent && event.isComposing)) return;
    const end = field.value.length;
    // Focus can arrive before the browser restores the selection.
    const caret = event.type === 'focus' ? end : field.selectionStart;
    let following = caret === end;
    if (!end) return;
    if (!following && (event.type !== 'input' || !editingLastLine(field, caret))) return;
    const guard = new AbortController();
    const stop = () => guard.abort();
    const reveal = () => {
      if (guard.signal.aborted) return;
      if (document.activeElement !== field || field.value.length !== end || field.selectionStart !== caret || field.selectionEnd !== caret) {
        stop();
        return;
      }
      // A correction before punctuation may still be scrolled offscreen during input.
      // Only keep the final line visible once the browser has revealed it.
      if (!following && field.scrollHeight - field.clientHeight - field.scrollTop > parseFloat(getComputedStyle(field).lineHeight) / 2) return;
      following = true;
      field.scrollTop = field.scrollHeight;
    };
    // A touch fling can continue after typing. Yield immediately to the next user gesture.
    for (const name of ['keydown', 'input', 'pointerdown', 'wheel', 'blur']) {
      field.addEventListener(name, stop, { signal: guard.signal, passive: true });
    }
    // After Reconnect the draft can fit until the keyboard reopens. A shorter
    // field need not emit a scroll event when its scroll position stays at zero.
    if ((event.type === 'focus' || caret !== end) && typeof ResizeObserver !== 'undefined') {
      const resize = new ResizeObserver(reveal);
      guard.signal.addEventListener('abort', () => resize.disconnect(), { once: true });
      resize.observe(field);
    }
    field.addEventListener('scroll', reveal, { signal: guard.signal });
    requestAnimationFrame(reveal);
  }
</script>

<form class="composer" class:expanded class:stacked={!expanded && (!!files || leading !== undefined)} class:with-leading={leading !== undefined} onsubmit={submit}>
  <label>
    <span class="sr-only">{label}</span>
    <textarea {@attach followKeyboard} onkeyup={showLastLine} onclick={revealEnd} oninput={revealEnd} onpaste={(event) => files?.paste(event)} bind:value rows="1" disabled={locked} {placeholder} aria-label={label}></textarea>
  </label>
  <div class="composer-footer">
    {#if leading}<div class="leading">{@render leading()}</div>{/if}
    {#if files}<Files draft={files} {locked} inline={!expanded} />{/if}
    <div class="context">{#if children}{@render children()}{/if}</div>
    <button class:start type="submit" disabled={!ready} aria-label={action} title={start ? undefined : action}>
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

  .expanded, .stacked { grid-template-columns: minmax(0, 1fr); }
  .expanded { padding: var(--space-3); }
  .composer:not(.expanded, .stacked) .composer-footer { display: contents; }
  .composer:not(.expanded) .context { grid-column: 1 / -1; }
  .context:empty { display: none; }
  .composer:not(.expanded, .stacked) button { grid-column: 2; grid-row: 1; }

  .stacked {
    gap: var(--space-1);
    padding: min(var(--space-2), var(--target-min-touch) / 4);
    border-radius: min(var(--space-6), var(--target-min-touch) / 2);
    border-color: var(--border-subtle);
  }

  .stacked textarea { padding: var(--space-1) var(--space-2); }
  .stacked .composer-footer {
    display: grid;
    grid-template-columns: max-content minmax(0, 1fr) var(--target-min-touch);
    gap: var(--space-1);
    --icon-lg: min(1.25rem, 24px);
    container: composer-actions / inline-size;
  }

  .stacked .context:has(:global(.suggestions)) { grid-column: -3; grid-row: 1; }
  @container composer-actions (width < calc(220px + 1rem)) {
    .stacked .composer-footer .context:has(:global(.suggestions)) { grid-column: 1 / -1; grid-row: auto; }
  }
  @container composer-actions (width < calc(264px + 1.25rem)) {
    .stacked.with-leading .composer-footer .context:has(:global(.suggestions)) { grid-column: 1 / -1; grid-row: auto; }
  }
  /* Fit the five icon buttons in one row at large text sizes. Below five
     touch targets and four narrow gaps, keep the separate suggestions row. */
  @media (orientation: portrait) {
    @container phone-thread (inline-size < 12rem) {
      .stacked:not(.with-leading) {
        padding: calc(var(--space-1) / 2);
        row-gap: calc(var(--space-1) / 2);
        & textarea { padding-block: calc(var(--space-1) / 2); }
        @media (height <= 38rem) {
          /* Keep the inset outside the scrollport so a partial line cannot show through it. */
          & label { padding-block: calc(var(--space-1) / 2); }
          & textarea { max-block-size: 1lh; padding-block: 0; }
        }
        & .composer-footer, & :global(.suggestions) { column-gap: calc(var(--space-1) / 4); }
        & :global(.suggestions button) { block-size: var(--target-min-touch); }
        @container composer-actions (width >= 230px) {
          & .composer-footer .context:has(:global(.suggestions)) { grid-column: 2; grid-row: 1; }
        }
      }
    }
  }
  .stacked.with-leading .composer-footer { grid-template-columns: repeat(2, max-content) minmax(0, 1fr) var(--target-min-touch); }
  .leading { grid-column: 1; grid-row: 1; }
  .stacked button { grid-column: -2; grid-row: 1; }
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

  /* Reserve up to four full lines for enlarged launch text when the keyboard is away. */
  :global(:root:not([data-keyboard])) .expanded textarea {
    max-block-size: clamp(30dvh, calc(4lh + 2 * var(--space-2)), 45dvh);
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
  button:not(.start):focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-thin);
  }
  button:disabled { opacity: var(--opacity-disabled); cursor: default; }
  .sr-only { position: absolute; inline-size: 1px; block-size: 1px; overflow: hidden; clip-path: inset(50%); }
</style>
