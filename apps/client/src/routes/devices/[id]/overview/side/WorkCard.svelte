<script lang="ts">
  import { onMount } from 'svelte';
  import Icon from '$lib/icons/Icon.svelte';
  import Switch from '$lib/forms/switch/Switch.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { MachineWorkCalls } from '$lib/devices/work/api';
  import { MachineWorkState } from '$lib/devices/work/work.svelte';
  import { WORK_CARD } from '$lib/devices/work/place';
  import '../geometry.css';
  import { EXCLUDED_HINT, TAKES_WORK, canExclude, clockTime, workLine } from './work';

  interface Props {
    calls: MachineWorkCalls;
    deviceId: string;
    now: () => Date;
    /** True when the page was opened at the fragment `WORK_CARD`: the card's heading takes focus. */
    reveal?: boolean;
  }

  const { calls, deviceId, now, reveal = false }: Props = $props();
  // The page mounts a new card for each device, so the ID never changes under this one.
  // svelte-ignore state_referenced_locally
  const machine = new MachineWorkState(calls, deviceId);
  const line = $derived(workLine(machine.work, now(), clockTime));
  const ready = $derived(machine.phase === 'ready');
  let heading: HTMLElement | undefined = $state();

  $effect(() => {
    void machine.load();
  });

  onMount(() => {
    if (reveal && heading) {
      // Firefox can lose the keyboard indication across a route change.
      const options = { focusVisible: true, preventScroll: false };
      heading.focus(options);
    }
  });

  // The metrics above the card can grow after the fragment receives focus.
  let revealed = false;
  $effect(() => {
    if (!reveal || !ready || !heading || revealed) return;
    const title = heading;
    const frame = requestAnimationFrame(() => {
      revealed = true;
      if (document.activeElement === title) title.scrollIntoView({ block: 'center', behavior: 'instant' });
    });
    return () => cancelAnimationFrame(frame);
  });
</script>

<!-- The switch "takes work" of the machine in the hub, and the exclusion from unnamed work (USE-004, USE-008, ROU-006). -->
<section class="overview-card work" aria-labelledby={WORK_CARD} aria-busy={machine.phase === 'loading' || machine.busy}>
  <h2 id={WORK_CARD} class="overview-card-title" tabindex="-1" bind:this={heading}><Icon name="carbon:tool-kit" />Work</h2>
  <p class="lead">{TAKES_WORK}</p>
  <ul>
    <li>
      <span class="what">
        <span class="name" id="overview-work-on">Takes work</span>
        <span class="detail" id="overview-work-line">
          {#if ready}{line.text}{#if line.command !== null}<code>{line.command}</code>{/if}{/if}
        </span>
      </span>
      <Switch
        checked={machine.work?.onInHub ?? true}
        labelledby="overview-work-on"
        describedby="overview-work-line"
        disabled={!ready || machine.busy}
        onchange={(next) => void machine.setOn(next)}
      />
    </li>
    <li>
      <span class="what">
        <span class="name" id="overview-work-named">Only work that names it</span>
        <span class="detail" id="overview-work-named-hint">{EXCLUDED_HINT}</span>
      </span>
      <Switch
        checked={machine.work?.excluded ?? false}
        labelledby="overview-work-named"
        describedby="overview-work-named-hint"
        disabled={!ready || machine.busy || !canExclude(machine.work)}
        onchange={(next) => void machine.setExcluded(next)}
      />
    </li>
  </ul>
  {#if machine.message !== null}
    <p class="message" role="status">
      {machine.message}
      {#if machine.phase === 'failed'}<FormButton size="sm" onclick={() => void machine.load()}>Retry</FormButton>{/if}
    </p>
  {/if}
</section>

<style>
  h2:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-focus);
    border-radius: var(--radius-sm);
  }

  .lead,
  .message {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .message {
    display: flex;
    align-items: center;
    gap: var(--space-3);
  }

  ul {
    display: flex;
    flex-direction: column;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    min-block-size: var(--space-12);
    padding-block: var(--space-2);
    border-block-start: var(--border-thin) solid var(--border-subtle);
  }

  li:first-child {
    border-block-start: 0;
  }

  .what {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: var(--space-1);
    min-inline-size: 0;
  }

  .name {
    color: var(--text);
    font-size: var(--text-sm);
  }

  .detail {
    color: var(--text-secondary);
    font-size: var(--text-xs);
    min-block-size: calc(var(--text-xs) * var(--leading-normal));
  }

  code {
    font-family: var(--font-mono);
    margin-inline-start: 0.25em;
  }
</style>
