<script lang="ts">
  import { targetChoices } from './draft';
  import type { RouteAdding } from './store.svelte';

  /** The applications that Anima installed, each with one recorded port; never a port that the person types (mockup routes, Frame 2). */
  const { adding }: { adding: RouteAdding } = $props();
  const choices = $derived(targetChoices(adding.targets, adding.draft.kind));
  const chosen = $derived(`${adding.draft.target}${adding.draft.port === null ? '' : `:${String(adding.draft.port)}`}`);
</script>

<fieldset class="choices">
  <legend>Application</legend>
  {#each choices as choice (choice.key)}
    <label class="choice">
      <input type="radio" name="route-target" value={choice.key} checked={choice.key === chosen} onchange={() => { adding.choose(choice.target, choice.port); }} />
      <span><b>{choice.target.name}</b><span class="sec">{choice.line}</span></span>
    </label>
  {:else}
    <p class="sec">No application that Anima installed publishes a port of this kind. Install one in Applications first.</p>
  {/each}
</fieldset>
{#if adding.unread.length > 0}<p class="sec">Not read now: {adding.unread.join(', ')}.</p>{/if}
<p class="sec">Only the ports that Docker publishes for an application that Anima installed. You cannot type a port.</p>

<style>
  .choices {
    min-inline-size: 0;
    overflow-wrap: anywhere;
    display: flex;
    flex-direction: column;
    margin: 0;
    padding: 0;
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-md);
    background: var(--surface-raised);
  }

  legend {
    margin-block-end: var(--space-2);
    padding: 0;
    font-size: var(--text-sm);
    font-weight: 500;
  }

  .choice {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-3) var(--space-4);
    font-size: var(--text-sm);
    cursor: pointer;
  }

  .choice + .choice {
    border-block-start: var(--border-thin) solid var(--border-subtle);
  }

  .choice span {
    min-inline-size: 0;
    display: flex;
    flex-direction: column;
  }

  b {
    font-weight: 500;
  }

  .sec {
    overflow-wrap: anywhere;
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .choices > .sec {
    padding: var(--space-3) var(--space-4);
  }
</style>
