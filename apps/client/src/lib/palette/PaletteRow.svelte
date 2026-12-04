<script lang="ts">
  import { saveLocalPreference } from '$lib/settings/file/bridge';
  import { settingsFileState } from '$lib/settings/file/state.svelte';
  import Segmented from '$lib/forms/segmented/Segmented.svelte';
  import SettingRow from '$lib/settings/SettingRow.svelte';
  import { applyPalette, PALETTES, storedPalette, storePalette, type Palette } from './palette';

  let palette = $state<Palette>(storedPalette(localStorage));
  let problem = $state<string | null>(null);
  $effect(() => {
    if (settingsFileState.revision > 0) {
      palette = storedPalette(localStorage);
      problem = null;
    }
  });

  async function choose(chosen: Palette): Promise<void> {
    palette = chosen;
    applyPalette(document.documentElement, chosen);
    try {
      storePalette(localStorage, chosen);
      problem = null;
      await saveLocalPreference('appearance', { palette: chosen });
    } catch {
      problem = settingsFileState.problem || 'Not saved on this device. Lasts until restart.';
    }
  }
</script>

<SettingRow label="Colours">
  <Segmented label="Colours" options={PALETTES.map((each) => ({ value: each.id, label: each.label }))} value={palette} onchange={choose} />
  {#snippet message()}
    {#if problem !== null}<p role="alert">{problem}</p>{/if}
  {/snippet}
</SettingRow>
