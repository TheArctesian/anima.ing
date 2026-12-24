<script lang="ts">
  import { useHub } from '$lib/hub/context';
  import { nodeCodeApi } from '../../nodes/api';
  import type { RecoveryScope } from '../remote/recovery';
  import { interrupted, observeProject, readProject } from './project';

  const { scope, review }: { scope: RecoveryScope; review: () => void } = $props();
  const api = nodeCodeApi(useHub());
  const target = $derived(readProject(scope.draft(interrupted)));
  let status = $state('');
  $effect(() => {
    status = '';
    if (target) return observeProject(scope, api, target, (text) => { status = text; });
  });
</script>

{#if target}
  <section aria-label="Interrupted project">
    <strong>{target.project} · {target.name}</strong>
    <span role="status">{status || 'Checking project…'}</span>
    <div>
      <button type="button" onclick={review}>Review project</button>
      <button type="button" onclick={() => scope.saveDraft(interrupted, '')}>Dismiss</button>
    </div>
  </section>
{/if}

<style>
  section { display: grid; padding: var(--space-3); gap: var(--space-1); overflow-wrap: anywhere; background: var(--surface-raised); border-radius: var(--space-3); }
  div { display: flex; flex-wrap: wrap; gap: var(--space-2); }
  button { min-block-size: var(--target-min-touch); font: inherit; color: var(--accent); background: transparent; border: 0; }
</style>
