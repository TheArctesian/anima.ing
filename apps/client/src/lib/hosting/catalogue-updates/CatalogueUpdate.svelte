<script lang="ts">
  import { resolve } from '$app/paths';
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { CatalogueUpdates } from './updates.svelte';
  import UpdateReview from './UpdateReview.svelte';
  import { offer, standing } from './words';

  /**
   * Tasks H317 and H320: what the catalogue offers one application that Anima installed from it. "Update to" opens the
   * notes and the changes of the recipe; a deprecated entry names its replacement; an entry that left the catalogue keeps
   * running, and nothing here removes or stops it.
   */
  const { updates, machineId, machineName, applicationId }: {
    updates: CatalogueUpdates; machineId: string; machineName: string; applicationId: string | null;
  } = $props();

  const application = $derived(updates.of(machineId, applicationId));
  let reviewing = $state(false);
  let busy = $state(false);
  let problem = $state('');

  async function undo(): Promise<void> {
    if (application === null) return;
    busy = true;
    problem = await updates.undo(machineId, application);
    busy = false;
  }
</script>

{#if application !== null}
  {@const words = offer(application)}
  {@const line = standing(application)}
  {@const replacement = application.deprecated?.replacement ?? null}
  <span class="catalogue">
    {#if words !== null}<FormButton size="sm" tone="ghost" onclick={() => { reviewing = true; }}>{words}</FormButton>{/if}
    {#if line !== ''}<span class="line">{line}</span>{/if}
    {#if application.state === 'SKIPPED' && updates.canIgnore}
      <FormButton size="sm" tone="ghost" {busy} pendingLabel="Undoing" aria-label="Offer the update of {application.name} again" onclick={() => void undo()}>Undo</FormButton>
    {/if}
    {#if replacement !== null}<a href="{resolve('/hosting/catalogue')}?entry={encodeURIComponent(replacement.id)}">Use {replacement.name}</a>{/if}
    {#if problem !== ''}<span class="problem" role="alert">{problem}</span>{/if}
  </span>
  {#if reviewing && application.update !== null}
    <UpdateReview {application} update={application.update} {machineName} canIgnore={updates.canIgnore}
      onignore={() => updates.ignore(machineId, application)} onClose={() => { reviewing = false; }} />
  {/if}
{/if}

<style>
  .catalogue { display: block; }
  .line { color: var(--text-secondary); }
  a { color: var(--accent); margin-inline-start: var(--space-2); }
  .problem { display: block; color: var(--status-down-text); }
</style>
