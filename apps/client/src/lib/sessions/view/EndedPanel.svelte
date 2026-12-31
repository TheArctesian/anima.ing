<script lang="ts">
  import StateMark from '$lib/states/StateMark.svelte';
  import Icon from '$lib/icons/Icon.svelte';
  import { press } from '$lib/motion/roles/press';
  import type { SessionEnding } from '../ending';
  import CopyDetails from './details/CopyDetails.svelte';

  interface Props {
    ending: SessionEnding;
    /** Whether the end is final: the hub's recorded reason has been asked for (D-4). */
    settled: boolean;
    reconnecting?: boolean;
    onreconnect: () => void;
    /** The device's certificate changed: the button runs a new connection test, since Reconnect would be refused (K4 §3). */
    certificateChanged?: boolean;
    /** The connection steps stand over it in the middle of the pane (5.7.3), so it stands in the middle under them. */
    underSteps?: boolean;
    /** The last picture of the display lies under it (RA-088): it stands in the middle, on a solid card. */
    over?: boolean;
    /** The text of "Copy details" for an end at `at` (TRL-009); no button without it. */
    details?: ((at: Date) => string) | undefined;
  }

  const { ending, settled, reconnecting = false, onreconnect, certificateChanged = false, underSteps = false, over = false, details }: Props = $props();
  let action: HTMLButtonElement | undefined = $state();
  /** The panel shows when the attempt stops, so this is the time of the end. */
  const endedAt = new Date();

  /** The button, for a caller whose dialog gives focus back to it. */
  export function actionButton(): HTMLButtonElement | undefined {
    return action;
  }
</script>

<!-- The reason is the plain text `ending` gives, never text from the hub or the gateway (RA-007, R-035). -->
<div class="ended" class:under-steps={underSteps} class:over role="status">
  <p class="reason">
    {#if !underSteps}<StateMark icon="carbon:unlink" tone="warning" compact />{/if}
    <span data-reason={ending.reason ?? 'unknown'}>{ending.text}</span>
  </p>
  <div class="actions">
    <button type="button" bind:this={action} disabled={!settled} onclick={onreconnect} {@attach press()}>
      <Icon name="carbon:renew" />
      <span>{certificateChanged ? 'Check certificate' : reconnecting ? 'Reconnecting…' : 'Reconnect'}</span>
    </button>
    {#if details !== undefined && settled}<CopyDetails text={() => details(endedAt)} />{/if}
  </div>
</div>

<style>
  .ended {
    max-inline-size: 100%;
    overflow-wrap: anywhere;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-3);
    color: var(--text);
  }

  /* One column with the steps over it: the reason and the one action stay under the step that stopped. */
  .under-steps {
    align-self: center;
    align-items: center;
    text-align: center;
  }

  /*
   * A card in the middle of the picture, as a dialog of the desktop sits over the dimmed windows. Solid, as each surface
   * in a session view is (MAT-008). Under the steps it keeps its place below them (MV-004).
   */
  .over {
    align-self: center;
    align-items: center;
    padding: var(--space-5) var(--space-6);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-panel);
    background: var(--surface-overlay);
    box-shadow: var(--elevation-3);
    text-align: center;
  }

  .over:not(.under-steps) {
    margin-block: auto;
  }

  .actions {
    max-inline-size: 100%;
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  .under-steps .actions,
  .over .actions {
    justify-content: center;
  }

  @container (max-width: 30rem) {
    .under-steps .actions {
      display: grid;
      inline-size: 100%;
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }

    .under-steps .actions > button:only-child {
      grid-column: 1 / -1;
    }
  }

  @container (max-width: 20rem) {
    .under-steps .actions {
      grid-template-columns: minmax(0, 1fr);
    }
  }

  .reason {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    margin: 0;
    font-size: var(--text-md);
    line-height: var(--leading-normal);
  }

  button {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    justify-content: center;
    max-inline-size: 100%;
    overflow-wrap: anywhere;
    min-block-size: var(--target-min-desktop);
    padding: var(--space-1) min(3cqi, var(--space-4));
    border: var(--border-thin) solid var(--accent);
    border-radius: var(--radius-control);
    background: var(--accent);
    color: var(--surface-base);
    font: inherit;
    transition: background-color var(--duration-press) var(--ease-enter);
  }

  @media (pointer: coarse) {
    button {
      min-block-size: var(--target-min-touch);
    }
  }

  button:active {
    background: var(--accent-pressed);
  }

  button:disabled {
    border-color: var(--border-strong);
    background: var(--surface-overlay);
    color: var(--text-secondary);
  }

  button:focus-visible {
    outline: var(--border-focus) solid var(--accent);
    outline-offset: var(--border-focus);
  }
</style>
