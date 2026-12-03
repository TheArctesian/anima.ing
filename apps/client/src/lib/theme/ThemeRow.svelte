<script lang="ts">
  import { saveLocalPreference } from '$lib/settings/file/bridge';
  import { settingsFileState } from '$lib/settings/file/state.svelte';
  import Segmented from '$lib/forms/segmented/Segmented.svelte';
  import SettingRow from '$lib/settings/SettingRow.svelte';
  import { crossFadeView } from '$lib/motion/view-transition/cross-fade';
  import { applyTheme, storedTheme, storeTheme, THEMES, type Theme } from './theme';

  let theme = $state<Theme>(storedTheme(localStorage));
  let problem = $state<string | null>(null);
  $effect(() => {
    if (settingsFileState.revision > 0) {
      theme = storedTheme(localStorage);
      problem = null;
    }
  });

  async function choose(chosen: Theme): Promise<void> {
    theme = chosen;
    // Only the operator's change fades; the start applies the stored theme at once (5.7.3 Theme change).
    crossFadeView(() => {
      applyTheme(document.documentElement, chosen);
    });
    try {
      storeTheme(localStorage, chosen);
      problem = null;
      await saveLocalPreference('appearance', { theme: chosen });
    } catch {
      problem = settingsFileState.problem || 'Not saved on this device. Lasts until restart.';
    }
  }
</script>

<SettingRow label="Theme">
  <Segmented label="Theme" options={THEMES.map((each) => ({ value: each.id, label: each.label }))} value={theme} onchange={choose} />
  {#snippet message()}
    {#if problem !== null}<p role="alert">{problem}</p>{/if}
  {/snippet}
</SettingRow>
