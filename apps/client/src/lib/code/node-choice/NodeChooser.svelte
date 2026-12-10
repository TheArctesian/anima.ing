<script lang="ts">
  import OsIcon from '$lib/devices/os/OsIcon.svelte';
  import { popover } from '$lib/motion/roles/transitions';
  import { menuPlace } from '../kit/menu';
  import { nodeChoice } from './context';
  import { HERE_ID, nodeChoices, osOfPlatform, type HereNode, type NodeChoice, type NodeDevice } from './nodes';

  // The node of the start question (TH182, mockup code-bots, "new thread, node chooser open"): this computer by its system
  // mark and name; open, it lists the devices of the hub with their system and state. A node that is down cannot be chosen.
  interface Props {
    /** Words that close the heading right after the node, with no space (the question mark). */
    end?: string;
  }

  const { end = '' }: Props = $props();
  const choosing = nodeChoice();
  const id = $props.id();
  let trigger = $state<HTMLButtonElement>();
  let open = $state(false);
  let here = $state<HereNode>({ name: null, os: osOfPlatform(globalThis.navigator?.platform ?? '') });
  let devices = $state<readonly NodeDevice[]>([]);
  let problem = $state<string | null>(null);
  let asks = 0;
  const list = $derived<readonly NodeChoice[]>(nodeChoices(here, devices));

  async function load(): Promise<void> {
    if (choosing === undefined) return;
    const ask = ++asks;
    const result = await choosing.read();
    if (ask !== asks) return;
    if (result.ok) {
      ({ here, devices } = result.value);
      problem = null;
    } else problem = result.error.message;
  }

  function toggle(): void {
    open = !open;
    if (open) void load();
  }

  function choose(node: NodeChoice): void {
    if (!node.choosable) return;
    open = false;
    trigger?.focus();
    if (node.id !== HERE_ID) choosing?.choose(node.id);
  }

  function onkeydown(event: KeyboardEvent): void {
    if (event.key !== 'Escape') return;
    open = false;
    trigger?.focus();
  }

  function onOutside(event: PointerEvent): void {
    if (open && event.target instanceof Node && !trigger?.parentElement?.contains(event.target)) open = false;
  }

  function place(node: HTMLElement): void {
    if (trigger === undefined) return;
    const spot = menuPlace(
      trigger.getBoundingClientRect(),
      { width: node.offsetWidth, height: node.offsetHeight },
      { width: document.documentElement.clientWidth, height: document.documentElement.clientHeight },
      { side: 'below', align: 'start', gap: Number.parseFloat(getComputedStyle(node).marginBlockStart) || 0 },
    );
    node.style.insetInlineStart = `${String(spot.left)}px`;
    node.style.insetBlockStart = `${String(spot.top)}px`;
    node.querySelector<HTMLElement>('button:not(:disabled)')?.focus();
  }
</script>

<svelte:document onpointerdown={onOutside} />

{#if choosing !== undefined}
  <span class="on">on</span>
  <span class="node">
    <button type="button" class="trigger" aria-haspopup="menu" aria-expanded={open} aria-controls="{id}-menu" bind:this={trigger} onclick={toggle}>
      <OsIcon os={here.os} size="sm" decorative /><span class="name">{list[0]?.name}</span>
    </button>{#if end !== ''}<span>{end}</span>{/if}
    {#if open}
      <div class="panel" id="{id}-menu" role="menu" aria-label="Node" tabindex="-1" {onkeydown} transition:popover={{ from: trigger }} {@attach place}>
        <p class="head">Node</p>
        {#each list as node (node.id)}
          <button type="button" role="menuitemradio" aria-checked={node.here} class="row" disabled={!node.choosable} onclick={() => choose(node)}>
            <OsIcon os={node.os} size="sm" decorative />
            <span class="name">{node.name}</span>
            {#if node.here}<span class="meta">this computer</span>{/if}
            <span class="state" class:down={node.state === 'down'}><span class="dot" aria-hidden="true"></span>{node.state === 'down' ? 'Down' : 'Up'}</span>
          </button>
        {/each}
        {#if problem !== null}<p class="meta" role="alert">The other nodes are not listed: {problem}</p>{/if}
      </div>
    {/if}
  </span>
{/if}

<style>
  .on {
    font-weight: var(--weight-regular);
  }

  .node {
    display: inline-flex;
    min-inline-size: 0;
    max-inline-size: 100%;
    font-weight: var(--weight-medium);
  }

  /* The same dotted underline as the project's name beside it. */
  .trigger {
    display: inline-flex;
    gap: var(--space-2);
    align-items: center;
    max-inline-size: 100%;
    padding: 0;
    border: 0;
    border-block-end: var(--border-thin) dotted var(--code-quiet-text);
    background: none;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }

  .trigger:hover,
  .trigger[aria-expanded='true'] {
    border-block-end-color: var(--text);
  }

  .trigger:focus-visible,
  .row:focus-visible {
    border-radius: var(--radius-sm);
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-focus);
  }

  .name {
    min-inline-size: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .panel {
    position: fixed;
    z-index: var(--layer-popover);
    display: grid;
    inline-size: min(calc(var(--space-16) * 4.5), calc(100vw - var(--space-8)));
    margin-block-start: var(--code-offset);
    padding: var(--code-menu-pad);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-md);
    background: var(--surface-overlay);
    box-shadow: var(--elevation-2);
    font-size: var(--code-text-body);
    font-weight: var(--weight-regular);
    letter-spacing: normal;
    text-align: start;
  }

  .head {
    margin: 0;
    padding: var(--space-2) var(--space-2) var(--space-1);
    color: var(--code-quiet-text);
    font-size: var(--code-text-meta);
  }

  .row {
    display: flex;
    gap: var(--space-2);
    align-items: center;
    min-block-size: var(--code-menu-item);
    padding: var(--space-1) var(--space-2);
    border: 0;
    border-radius: var(--radius-sm);
    background: none;
    color: var(--text);
    font: inherit;
    text-align: start;
    cursor: pointer;
  }

  .row:hover:not(:disabled),
  .row[aria-checked='true'] {
    background: var(--surface-hover);
  }

  .row:disabled {
    color: var(--text-tertiary);
    cursor: not-allowed;
  }

  .row .name {
    flex: 1;
  }

  .meta {
    margin: 0;
    color: var(--code-quiet-text);
    font-size: var(--code-text-meta);
  }

  .state {
    display: inline-flex;
    gap: var(--space-1);
    align-items: center;
    color: var(--code-quiet-text);
    font-size: var(--code-text-meta);
  }

  .dot {
    inline-size: var(--space-2);
    block-size: var(--space-2);
    border-radius: var(--radius-full, 50%);
    background: var(--status-up);
  }

  .down .dot {
    background: var(--status-down);
  }
</style>
