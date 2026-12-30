<script lang="ts">
  import { hubIsHosted } from '$lib/hosted/mark';
  import { useHub } from '$lib/hub/context';
  import { hubName, statusLabel } from '../nav';

  interface Props {
    /** The bar shows icons only: the dot stands in for the words, which stay as the tooltip and the accessible name. */
    iconOnly?: boolean;
  }

  const { iconOnly = false }: Props = $props();
  const hub = useHub();
  const connected = $derived(hub.status.current.connection === 'connected');
</script>

<!--
  One row shaped like the bar's items: the state's dot in the icon column, then the hub's name. The status words stay in
  the page as the accessible name and the tooltip, directly above Extensions and Settings (NAV-003, R-224); the hub's
  name is drawn from `data-hub`, so the status line's text stays the state alone.
-->
<p class="hub-name"><span class="words">{hubName(hub.address.origin, hubIsHosted(hub.address.origin))}</span></p>
<p
  class="status"
  data-hub={hubName(hub.address.origin, hubIsHosted(hub.address.origin))}
  title={iconOnly ? statusLabel(hub.status.current) : `${statusLabel(hub.status.current)}: ${hub.address.origin}`}
>
  <span class="dot-box" aria-hidden="true"><span class="dot" class:connected></span></span><span class="words">{statusLabel(hub.status.current)}</span>
</p>

<style>
  /* The name's own line is only for assistive technology; the status row shows it. */
  .hub-name {
    position: absolute;
    inline-size: var(--border-thin);
    block-size: var(--border-thin);
    margin: 0;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  /* The height of an item and a height set from tokens, so the font swap cannot move the divider (MOT-007). */
  .status {
    display: flex;
    flex: none;
    align-items: center;
    gap: var(--space-3);
    box-sizing: border-box;
    block-size: var(--control-md);
    margin: calc(-1 * var(--border-focus)) 0 var(--space-3);
    padding: 0 var(--space-3);
    background: var(--surface-raised);
    border-radius: 0 0 var(--radius-panel) var(--radius-panel);
    overflow: hidden;
    color: var(--text-secondary);
    font-size: var(--text-sm);
    white-space: nowrap;
  }

  .status::after {
    content: attr(data-hub) / '';
    overflow: hidden;
    text-overflow: ellipsis;
  }

  /* The meter of the monthly usage sits over the end of the row (NAV-016); the name ends before it. */
  :global(:root:not([data-nav='icons']) .hub-row:has(> .usage-meter)) .status {
    padding-inline-end: calc(var(--control-md) + var(--space-2));
  }

  .status > .words {
    position: absolute;
    inline-size: var(--border-thin);
    block-size: var(--border-thin);
    overflow: hidden;
    clip-path: inset(50%);
  }

  /* The dot is centred in a box as wide as an item's icon, so it sits under the icons above it. */
  .dot-box {
    display: inline-flex;
    flex: none;
    justify-content: center;
    inline-size: var(--icon-md);
  }

  /*
   * Connected is a filled dot and anything else a ring, so the state is a shape and not a colour alone (UI-003). The
   * dot is the size of the other status dots of the app.
   */
  .dot {
    display: block;
    flex: none;
    box-sizing: border-box;
    inline-size: var(--space-2);
    block-size: var(--space-2);
    border: var(--border-thin) solid var(--text-secondary);
    border-radius: var(--radius-pill);
  }

  .dot.connected {
    border-color: transparent;
    background: var(--status-up);
    box-shadow: 0 0 0 var(--space-1) var(--status-up-tint);
  }

  @media (forced-colors: active) {
    .dot {
      /* stylelint-disable-next-line scale-unlimited/declaration-strict-value -- forced colours use system colours, not tokens */
      border-color: CanvasText;
    }

    .dot.connected {
      /* stylelint-disable-next-line scale-unlimited/declaration-strict-value -- forced colours use system colours, not tokens */
      background: Highlight;
    }
  }

  /* Icons only: the dot alone, centred; the name and the words stay in the page (UI-015, MOT-006). */
  :global(:root[data-nav='icons']) .status {
    justify-content: center;
    gap: 0;
    padding: 0;
  }

  :global(:root[data-nav='icons']) .status::after {
    content: none;
  }
</style>
