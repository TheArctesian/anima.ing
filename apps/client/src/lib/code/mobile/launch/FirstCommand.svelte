<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { CommandReceipt, RemoteCodeApi } from '../api';
  import type { RecoveryScope } from '../remote/recovery';
  import { watchRemote } from '../remote/receipt.svelte';
  import { commandMessage, commandWaiting } from '../remote/status';
  const { api, scope, id, focusThread }: { api: RemoteCodeApi; scope: RecoveryScope; id: string; focusThread?: () => void } = $props();
  let first = $state.raw<CommandReceipt | null>(null);
  let retry = $state<(() => void) | null>(null);
  let focusedRetry: HTMLButtonElement | undefined;
  let busy = $state(false);

  let warning = $state<HTMLParagraphElement>();

  function retryScroll(box: DOMRect, start: number, navTop: number) {
    // The reader may see the receipt while the entire action is behind navigation.
    // Leave the scroll position alone if they have moved past the receipt and action.
    if (start >= navTop || box.bottom <= 0 || box.height > navTop) return 0;
    // WebKit can leave the last line behind the fixed bar with nearest alignment.
    // Respect any extra clearance for notices without hiding the top of the action.
    const padding = parseFloat(getComputedStyle(document.documentElement).scrollPaddingBottom) || 0;
    const limit = Math.max(box.height, Math.min(navTop, window.innerHeight - padding));
    const together = box.bottom - start <= limit;
    if (!together && box.top >= navTop) return 0;
    const gap = together ? Math.min(8, (limit - (box.bottom - start)) / 2) : 0;
    return together && start < gap ? Math.floor(start - gap) : Math.max(0, Math.ceil(box.bottom + gap - limit));
  }

  // Keep the qualification visible with Retry, without moving keyboard focus.
  function revealRetry(button: HTMLButtonElement) {
    const frame = requestAnimationFrame(() => {
      const bar = document.getElementById('main-nav')?.getBoundingClientRect();
      if (!warning || !bar?.height || bar.top <= 0) return;
      const box = button.getBoundingClientRect();
      const start = warning.getBoundingClientRect().top;
      const shift = retryScroll(box, start, bar.top);
      if (shift !== 0) window.scrollBy({ top: shift, behavior: 'instant' });
    });
    return () => cancelAnimationFrame(frame);
  }

  $effect(() => {
    const command = id;
    first = null;
    retry = null;
    let active = true;
    let checking = false;
    let settled = false;
    async function readFirst(id: string): Promise<void> {
      if (settled || checking) return;
      checking = true;
      busy = true;
      const authorized = await scope.authorize();
      if (!active) return;
      const result = authorized.ok ? await api.command(id) : authorized;
      checking = false;
      if (!active) return;
      busy = false;
      if (result.ok && focusedRetry && document.activeElement === focusedRetry) focusThread?.();
      retry = result.ok ? null : () => { void readFirst(id); };
      first = result.ok ? result.value : null;
      settled = result.ok && !commandWaiting(result.value);
    }
    void readFirst(command);
    const remove = watchRemote(() => { void readFirst(command); });
    return () => {
      active = false;
      remove();
    };
  });
</script>

{#if retry}
  <p bind:this={warning} role="status">The hub could not confirm whether the first prompt arrived.</p>
  <FormButton {@attach revealRetry} size="lg" reflow {busy} onclick={retry}
    onfocus={event => { focusedRetry = event.currentTarget; }} onblur={() => { focusedRetry = undefined; }}>Check first prompt</FormButton>
{:else if first !== null}
  <p role="status">First prompt · {commandMessage(first)}</p>
{:else if busy}
  <p role="status">Checking first prompt delivery…</p>
{/if}
