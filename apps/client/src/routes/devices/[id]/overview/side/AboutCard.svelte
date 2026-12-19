<script lang="ts">
  import Icon from '$lib/icons/Icon.svelte';
  import '../geometry.css';
  import { resolve } from '$app/paths';
  import { MACHINE_UPDATES_SECTION } from '$lib/updates/machines/section';
  import { aboutFacts, updateAvailable, type SideDevice } from './side';

  const { device }: { device: SideDevice } = $props();
  const facts = $derived(aboutFacts(device));
</script>

<!-- What the device is: its system, its kind, its tags, its daemon and its session limit (R-224). -->
<section class="overview-card about" aria-labelledby="overview-about">
  <h2 id="overview-about" class="overview-card-title"><Icon name="carbon:information" />About</h2>
  <dl>
    {#each facts as fact (fact.label)}
      <div><dt>{fact.label}</dt><dd>
        {fact.text}
        {#if fact.label === 'Daemon' && updateAvailable(device)}
          <a class="update" href="{resolve('/settings')}#{MACHINE_UPDATES_SECTION}">Update available</a>
        {/if}
      </dd></div>
    {/each}
    <div>
      <dt>Tags</dt>
      <dd class="tags">
        {#each device.tags as tag (tag)}<span class="tag">{tag}</span>{:else}None{/each}
      </dd>
    </div>
  </dl>
</section>

<style>
  dl {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    margin: 0;
    font-size: var(--text-sm);
  }

  dl > div {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1.5fr);
    gap: var(--space-3);
  }

  dt {
    color: var(--text-secondary);
  }

  dd {
    margin: 0;
    color: var(--text);
    overflow-wrap: anywhere;
  }

  .update {
    color: var(--accent);
    white-space: nowrap;
  }

  .update:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-focus);
  }

  .tags {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1);
  }

  .tag {
    padding: 0 var(--space-2);
    border-radius: var(--radius-sm);
    background: var(--surface-sunken);
    color: var(--text-secondary);
  }
</style>
