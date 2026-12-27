import { onDestroy, tick } from 'svelte';

/** Only hand off keyboard focus when the computer confirms the visible request. */
export function requestFocus() {
  let current: HTMLElement | undefined;
  let pending: AbortController | undefined;
  function cancel() {
    pending?.abort();
    pending = undefined;
  }
  onDestroy(cancel);
  return {
    remember(event: MouseEvent | undefined) {
      cancel();
      if (event?.detail !== 0) return;
      pending = new AbortController();
      const { signal } = pending;
      document.addEventListener('focusin', cancel, { signal });
      document.addEventListener('pointerdown', cancel, { signal });
    },
    recorded() {
      const handoff = pending;
      if (!handoff) return;
      pending = undefined;
      const previous = current;
      void tick().then(() => {
        const moved = handoff.signal.aborted;
        handoff.abort();
        if (moved || current === previous || !current?.isConnected || current.closest('[hidden], [inert]')) return;
        if (document.activeElement === document.body) current.focus();
      });
    },
    subject(node: HTMLElement) {
      current = node;
      return () => {
        if (current === node) current = undefined;
        cancel();
      };
    },
    cancel,
  };
}
