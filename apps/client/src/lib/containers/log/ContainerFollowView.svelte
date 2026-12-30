<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { FollowCalls, FollowPage, FollowReceipt } from './api';

  const { calls, container, tail = 200, onactive }: {
    calls: FollowCalls; container: string; tail?: number; onactive?: (active: boolean) => void;
  } = $props();
  let phase = $state<'idle' | 'starting' | 'pending' | 'following' | 'reconnecting' | 'ended'>('idle');
  let notice = $state('');
  let entries = $state.raw<FollowPage['entries']>([]);
  let receipt: FollowReceipt | null = null;
  let after: string | null = null;
  let timer: ReturnType<typeof setTimeout> | undefined;
  let generation = 0;
  let lastRead = 0;
  let lastSequence = 0;
  let reading: number | null = null;
  const busy = $derived(phase !== 'idle' && phase !== 'ended');

  let controls = $state<HTMLDivElement>();

  // Restoring the snapshot inserts its heading and filters above the keyboard action.
  $effect(() => {
    void busy;
    const button = controls?.querySelector<HTMLButtonElement>('button:focus-visible');
    if (!button) return;
    const frame = requestAnimationFrame(() => {
      if (document.activeElement !== button || !button.matches(':focus-visible')) return;
      button.scrollIntoView({ block: 'nearest', inline: 'nearest', behavior: 'instant' });
    });
    return () => cancelAnimationFrame(frame);
  });

  function current(next: FollowReceipt): boolean {
    return next.deviceId === calls.deviceId && next.containerId === container;
  }

  function finish(message: string): void {
    generation += 1;
    clearTimeout(timer);
    if (receipt !== null) void calls.stop(receipt.followId);
    receipt = null;
    after = null;
    entries = [];
    onactive?.(false);
    phase = 'ended';
    notice = message;
  }

  function schedule(run: number): void {
    clearTimeout(timer);
    if (document.hidden) return;
    timer = setTimeout(() => { void page(run); }, 2_000);
  }

  async function begin(): Promise<void> {
    if (busy) return;
    const run = ++generation;
    phase = 'starting';
    onactive?.(true);
    notice = '';
    const id = crypto.randomUUID();
    lastSequence = 0;
    const started = await calls.start(container, id, tail);
    const result = started.ok ? started : await calls.status(id);
    if (run !== generation) {
      if (result.ok && result.value !== null && current(result.value)) void calls.stop(result.value.followId);
      return;
    }
    if (!result.ok || result.value === null || !current(result.value)) {
      finish('The follow could not start.');
      return;
    }
    receipt = result.value;
    lastRead = Date.now();
    await page(run);
  }

  async function page(run: number): Promise<void> {
    const selected = receipt;
    if (run !== generation || selected === null || reading === run || document.hidden) return;
    reading = run;
    const result = await calls.page(selected.followId, after);
    if (reading === run) reading = null;
    if (run !== generation || document.hidden) return;
    if (!result.ok) {
      reconnect(run, result.error.code);
      return;
    }
    receive(run, selected.followId, result.value);
  }

  function reconnect(run: number, reason: string): void {
    if (Date.now() - lastRead >= 16_000 || reason !== 'unreachable') {
      finish('The follow could not reconnect.');
      return;
    }
    phase = 'reconnecting';
    schedule(run);
  }

  function receive(run: number, followId: string, read: FollowPage | null): void {
    if (read === null || !current(read.receipt) || read.receipt.followId !== followId) {
      finish('The follow is unavailable.');
      return;
    }
    if (read.receipt.state === 'ENDED' || read.receipt.state === 'UNAVAILABLE') {
      finish(read.gap?.reason === 'SOURCE_RESET' ? 'The source reset. This follow has ended.' : 'The follow has ended.');
      return;
    }
    lastRead = Date.now();
    after = read.nextCursor ?? after;
    if (read.gap !== null) {
      notice = read.gap.reason === 'RETENTION' ? 'Some earlier lines have expired.' : 'The source reported a gap.';
    }
    append(read.entries);
    phase = read.receipt.state === 'FOLLOWING' ? 'following' : 'pending';
    schedule(run);
  }

  function append(lines: FollowPage['entries']): void {
    const fresh = lines.filter((entry) => Number.isSafeInteger(Number(entry.sequence)) && Number(entry.sequence) > lastSequence);
    if (fresh.length > 0) lastSequence = Number(fresh[fresh.length - 1]?.sequence ?? lastSequence);
    entries = bounded([...entries, ...fresh]);
  }

  function bounded(lines: FollowPage['entries']): FollowPage['entries'] {
    let bytes = 0;
    let from = lines.length;
    const encoder = new TextEncoder();
    for (let index = lines.length - 1; index >= Math.max(0, lines.length - 1_000); index -= 1) {
      const line = lines[index];
      if (line === undefined) break;
      bytes += encoder.encode(line.text).length + 1;
      if (bytes > 256 * 1_024) break;
      from = index;
    }
    return lines.slice(from);
  }

  onMount(() => {
    const visibility = () => {
      if (document.hidden) clearTimeout(timer);
      else if (receipt !== null) schedule(generation);
    };
    document.addEventListener('visibilitychange', visibility);
    return () => { document.removeEventListener('visibilitychange', visibility); };
  });
  onDestroy(() => { finish(''); });
</script>

<section class="follow" aria-label="Live container follow">
  <div class="controls" bind:this={controls}>
    <FormButton size="sm" tone="secondary" onclick={() => {
      if (busy) finish('Stopped following.');
      else void begin();
    }}>{busy ? 'Stop follow' : 'Follow live'}</FormButton>
    <span role="status">{phase === 'starting' || phase === 'pending' ? 'Waiting for the machine' : phase === 'following' ? 'Following live' : phase === 'reconnecting' ? 'Reconnecting' : notice}</span>
  </div>
  {#if notice !== '' && busy}<p role="status">{notice}</p>{/if}
  {#if entries.length > 0}
    <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
    <ol tabindex="0" aria-label="Live log lines, oldest first">
      {#each entries as line (line.sequence)}
        <li><span>{line.text}</span>{#if line.cut}<small>Line cut</small>{/if}</li>
      {/each}
    </ol>
  {/if}
</section>

<style>
  .follow { display: grid; gap: var(--space-2); }
  .controls { display: flex; align-items: center; gap: var(--space-3); }
  .controls :global(button:focus-visible) { scroll-margin-block: var(--space-2); }
  @media (pointer: coarse), (max-width: 767.98px) {
    .controls { --control-sm: var(--target-min-touch); }
  }
  .controls span, p, small { margin: 0; color: var(--text-secondary); font-size: var(--text-sm); }
  ol {
    max-block-size: 42vh;
    overflow: auto;
    margin: 0;
    padding: var(--space-3);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-md);
    background: var(--surface-sunken);
    list-style: none;
    font: var(--text-sm) var(--font-mono);
  }
  li { white-space: pre-wrap; overflow-wrap: anywhere; }
  small { margin-inline-start: var(--space-2); }
</style>
