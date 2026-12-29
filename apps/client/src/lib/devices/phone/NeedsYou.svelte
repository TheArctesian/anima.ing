<script lang="ts">
  import { tick } from 'svelte';
  import { resolve } from '$app/paths';
  import { ago, isProgram, programName } from '$lib/agent-threads/thread';
  import { press } from '$lib/motion/roles/press';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import Icon from '$lib/icons/Icon.svelte';
  import type { inbox } from './attention';

  const { items, now, fallback }: {
    items: ReturnType<typeof inbox>;
    now: number;
    fallback?: () => HTMLElement | undefined;
  } = $props();
  const time = $derived(new Date(now));
  const label = $derived(items.total === 1 ? '1 pending request' : String(items.total) + ' pending requests');
  const first = $derived(items.threads.at(0) ?? items.alerts.at(0) ?? items.holds.at(0));
  let open = $state(false);
  let trigger = $state<HTMLButtonElement>();

  let requests = $state<HTMLDivElement>();
  // If the focused request disappears, let the person choose the next one.
  $effect.pre(() => {
    void items;
    const focused = document.activeElement;
    if (!open || !focused || !requests?.contains(focused)) return;
    const dialog = requests.closest<HTMLElement>('[role="dialog"]');
    void tick().then(() => {
      if (open && !focused.isConnected && document.activeElement === document.body) dialog?.focus();
    });
  });

  function dismiss(): void {
    open = false;
  }
</script>

{#if items.total > 0}
  <button
    type="button" class="phone-head-button requests" tabindex="0" bind:this={trigger}
    title={label} aria-label={label} aria-haspopup="dialog" onclick={() => { open = true; }} {@attach press()}
  >
    <Icon name="carbon:notification" size="lg" />
    <span class="count" aria-hidden="true">{items.total > 99 ? '99+' : items.total}</span>
  </button>
{/if}

<Modal {open} title="Requests" dismissible reflow solid onClose={dismiss} returnTo={() => trigger ?? fallback?.()}>
  <div bind:this={requests}>
    {#if items.incomplete || items.total === 0}
      <p role="status">{items.incomplete ? 'Some requests could not be checked.' : 'No pending requests.'}</p>
    {/if}
    {#if items.total > 0}
      {#each items.threads as thread (thread.id)}
        <a tabindex="0" onclick={dismiss} data-autofocus={first === thread || undefined} href={resolve(`/code?thread=${encodeURIComponent(thread.id)}`)} {@attach press()}>
          <span>{thread.name} · {isProgram(thread.program) ? programName(thread.program) : thread.program}</span>
          <small>{ago(new Date(thread.activityAt), time)}</small>
          <span class="reason">{thread.title || 'Open request'}</span>
        </a>
      {/each}
      {#each items.alerts as alert (alert.id)}
        <a tabindex="0" onclick={dismiss} data-autofocus={first === alert || undefined} href="{resolve('/devices')}/{encodeURIComponent(alert.deviceId)}" {@attach press()}>
          <span>{alert.name} · {alert.label}</span>
          {#if alert.at}<small>Checked {ago(new Date(alert.at), time)}</small>{/if}
          <span class="reason">{alert.check}</span>
        </a>
      {/each}
      {#each items.holds as hold (hold.deviceId)}
        <a tabindex="0" onclick={dismiss} data-autofocus={first === hold || undefined} href="{resolve('/devices')}/{encodeURIComponent(hold.deviceId)}" {@attach press()}>
          <span>{hold.name} · Work paused</span>
          <span class="reason">Jobs refused or lost · Paused until {new Date(hold.until).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })}</span>
        </a>
      {/each}
    {/if}
  </div>
</Modal>

<style>
  .phone-head-button.requests {
    position: relative;
    background: none;
    border-color: transparent;
    color: var(--text-secondary);
  }

  .requests .count {
    position: absolute;
    inset-block-start: 0;
    inset-inline-end: 0;
    padding-inline: 0.25em;
    min-inline-size: 1.4em;
    border-radius: var(--radius-pill);
    font-size: min(var(--text-xs), 16px);
    line-height: 1.4;
    font-weight: var(--weight-medium);
    background: var(--accent-tint);
    color: var(--accent);
  }

  p {
    margin: 0;
    padding: var(--space-2) min(var(--space-3), 4vw);
    color: var(--text-secondary);
    overflow-wrap: anywhere;
  }

  p + a,
  a + a { border-block-start: var(--border-thin) solid var(--border-subtle); }

  a {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-1) var(--space-2);
    padding: var(--space-3) min(var(--space-3), 4vw);
    color: inherit;
    text-decoration: none;
    overflow-wrap: anywhere;
    scroll-margin-block-end: var(--space-2);
    min-block-size: var(--target-min-touch);
  }

  span {
    overflow-wrap: anywhere;
  }

  .reason, small {
    font-size: var(--text-sm);
    color: var(--text-secondary);
  }

  .reason {
    grid-column: 1 / -1;
  }
</style>
