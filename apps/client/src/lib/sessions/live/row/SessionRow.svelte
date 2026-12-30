<script lang="ts">
  import Icon from '$lib/icons/Icon.svelte';
  import { press } from '$lib/motion/roles/press';
  import type { LiveSession } from '../api';
  import { startedTime } from '../live';
  import { STOP_REFUSED } from '../stopping.svelte';

  interface Props {
    session: LiveSession;
    seconds: boolean;
    /** Why the hub refused to stop it, or `null`. */
    failure: string | null;
    stopping: boolean;
    onstop: () => void;
  }

  const id = $props.id();
  const { session, seconds, failure, stopping, onstop }: Props = $props();
  /** SSH is a terminal; RDP and VNC are a screen. */
  const icon = $derived(session.protocol === 'SSH' ? 'carbon:terminal' : 'carbon:screen');
</script>

<!-- The inside of one row of the Live sessions panel: the kind, the facts and Stop. The row itself is the panel's, so it
     keeps its own motion. -->
<span class="kind" aria-hidden="true"><Icon name={icon} /></span>
<div class="facts">
  <div class="identity">
    <strong>{session.deviceName}</strong>
    <time id="{id}-start" datetime={session.startedAt}>{startedTime(session, seconds)}</time>
  </div>
  <!-- The failure takes the place of the details line; the sizer holds its size in every row, so a refused Stop moves
       nothing (MOT-007). -->
  <span class="slot">
    <span class="failure sizer" aria-hidden="true"><Icon name="carbon:warning-alt" />{STOP_REFUSED}</span>
    <span class="meta" id="{id}-details" class:covered={failure !== null}>{session.protocol} · {session.operatorName} · {session.clientAddr}</span>
    {#if failure !== null}
      <span class="failure" role="alert"><Icon name="carbon:warning-alt" />{failure}</span>
    {/if}
  </span>
</div>
<!-- tabindex="0": WebKit skips plain buttons when Tab is pressed unless they are focusable (NAV-005). -->
<button
  type="button"
  class="stop"
  tabindex="0"
  aria-label="Stop session on {session.deviceName}"
  aria-describedby="{id}-start {id}-details"
  data-stop={session.id}
  aria-busy={stopping}
  aria-disabled={stopping}
  onclick={onstop}
  {@attach press()}
>
  {stopping ? 'Stopping' : 'Stop'}
</button>

<style>
  /* The kind of session at a glance: a terminal or a screen on a tile. */
  .kind {
    display: inline-grid;
    place-items: center;
    inline-size: var(--control-md);
    block-size: var(--control-md);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-md);
    color: var(--text-secondary);
  }

  .facts {
    display: flex;
    flex-direction: column;
    gap: var(--border-focus);
    min-inline-size: 0;
  }

  .identity {
    display: flex;
    align-items: baseline;
    flex-wrap: wrap;
    column-gap: var(--space-2);
  }

  time {
    color: var(--text-secondary);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .facts strong {
    overflow: hidden;
    font-weight: var(--weight-medium);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .meta {
    color: var(--text-secondary);
    overflow-wrap: anywhere;
  }

  .covered {
    visibility: hidden;
  }

  .slot {
    display: grid;
  }

  .slot > * {
    grid-area: 1 / 1;
  }

  .sizer {
    visibility: hidden;
  }

  .stop {
    flex: none;
    box-sizing: border-box;
    min-block-size: var(--control-sm);
    /* Fits "Stopping" as well as "Stop", so busy resizes nothing (MOT-007). */
    min-inline-size: calc(var(--space-16) * 1.5);
    padding: 0 var(--space-3);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-md);
    background: transparent;
    color: var(--text-secondary);
    font: inherit;
  }

  @media (any-pointer: coarse) {
    .stop { min-block-size: max(var(--control-sm), var(--target-min-touch)); }
  }

  .stop:hover:not([aria-disabled='true']) {
    border-color: var(--border-strong);
    color: var(--text);
  }

  .stop:focus-visible {
    outline: var(--border-focus) solid var(--accent);
    outline-offset: var(--border-focus);
  }

  /* --text on --status-down-tint is 7.9:1; the icon keeps the meaning off colour alone. */
  .failure {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    margin: 0;
    padding: var(--space-1) var(--space-2);
    border-radius: var(--radius-md);
    background: var(--status-down-tint);
    color: var(--text);
  }
</style>
