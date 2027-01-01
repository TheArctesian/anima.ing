<script lang="ts">
  import Field from '$lib/forms/field/Field.svelte';
  import Select from '$lib/forms/input/Select.svelte';
  import { targetChoices } from './draft';
  import type { RouteAdding } from './store.svelte';

  /** The applications that Anima installed, each with one recorded port; never a port that the person types (mockup routes, Frame 2). */
  const { adding }: { adding: RouteAdding } = $props();
  const choices = $derived(targetChoices(adding.targets, adding.draft.kind));
  const chosen = $derived(`${adding.draft.target}${adding.draft.port === null ? '' : `:${String(adding.draft.port)}`}`);
  const known = $derived(choices.some((choice) => choice.key === chosen));

  function choose(key: string): void {
    const choice = choices.find((each) => each.key === key);
    if (choice !== undefined) adding.choose(choice.target, choice.port);
  }
</script>

<div>
  {#if choices.length > 0}
    <Field label="Application" constraint={adding.draft.kind === 'REDIRECT' ? undefined : 'Each port that Docker publishes for an application that Anima installed.'}>
      {#snippet children(link)}
        <Select {...link} value={known ? chosen : ''} onchange={(event) => { choose(event.currentTarget.value); }}>
          <option value="" disabled>Choose an application</option>
          {#each choices as choice (choice.key)}<option value={choice.key}>{choice.target.name}, {choice.line}</option>{/each}
        </Select>
      {/snippet}
    </Field>
  {:else}
    <p>No application that Anima installed publishes a port of this kind. Install one in Applications first.</p>
  {/if}
  {#if adding.unread.length > 0}<p>Not read now: {adding.unread.join(', ')}.</p>{/if}
</div>

<style>
  div { display: grid; gap: var(--space-2); min-inline-size: 0; }
  div :global(.select) { inline-size: 100%; }
  p { margin: 0; color: var(--text-secondary); font-size: var(--text-sm); overflow-wrap: anywhere; }
</style>
