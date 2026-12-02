<script lang="ts">
  import { saveLocalPreference } from '$lib/settings/file/bridge';
  import { settingsFileState } from '$lib/settings/file/state.svelte';
  import Segmented from '$lib/forms/segmented/Segmented.svelte';
  import SettingRow from '$lib/settings/SettingRow.svelte';
  import { applyMotion, MOTION_CHOICES, storedMotion, storeMotion, type MotionChoice } from './motion-choice';

  let motion = $state<MotionChoice>(storedMotion(localStorage));
  let problem = $state<string | null>(null);
  $effect(() => {
    if (settingsFileState.revision > 0) {
      motion = storedMotion(localStorage);
      problem = null;
    }
  });

  async function choose(chosen: MotionChoice): Promise<void> {
    motion = chosen;
    applyMotion(document.documentElement, chosen);
    try {
      storeMotion(localStorage, chosen);
      problem = null;
      await saveLocalPreference('appearance', { motion: chosen });
    } catch {
      problem = settingsFileState.problem || 'Not saved on this device. Lasts until restart.';
    }
  }
</script>

<SettingRow label="Reduce motion">
  <Segmented label="Reduce motion" options={MOTION_CHOICES.map((each) => ({ value: each.id, label: each.label }))} value={motion} onchange={choose} />
  {#snippet message()}
    {#if problem !== null}<p role="alert">{problem}</p>{/if}
  {/snippet}
</SettingRow>
