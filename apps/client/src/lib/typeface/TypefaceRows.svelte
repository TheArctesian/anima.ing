<script lang="ts">
  import { saveLocalPreference } from '$lib/settings/file/bridge';
  import { settingsFileState } from '$lib/settings/file/state.svelte';
  import Segmented from '$lib/forms/segmented/Segmented.svelte';
  import SettingRow from '$lib/settings/SettingRow.svelte';
  import { applyTypefaces, storedTypefaces, storeTypeface, TEXT_ROLES, type TextRole, type Typeface, type TypefaceChoice } from './typeface';

  let choice = $state<TypefaceChoice>(storedTypefaces(localStorage));
  let problem = $state<string | null>(null);
  $effect(() => {
    if (settingsFileState.revision > 0) {
      choice = storedTypefaces(localStorage);
      problem = null;
    }
  });

  async function choose<R extends TextRole>(role: R, typeface: Typeface<R>): Promise<void> {
    choice = { ...choice, [role]: typeface };
    applyTypefaces(document.documentElement, choice);
    try {
      storeTypeface(localStorage, role, typeface);
      problem = null;
      await saveLocalPreference('appearance', { [role === 'ui' ? 'interfaceFont' : 'monospaceFont']: typeface });
    } catch {
      problem = settingsFileState.problem || 'Not saved on this device. Lasts until restart.';
    }
  }
</script>

<!-- Keep both halves readable when large text wraps the font name. -->
{#snippet dyslexic()}<span>Open<wbr />Dyslexic</span>{/snippet}

{#each TEXT_ROLES as role, index (role.id)}
  <SettingRow label={role.label}>
    <Segmented
      label={role.label}
      options={role.choices.map((typeface) => ({ value: typeface.id, label: typeface.id === 'opendyslexic' ? dyslexic : typeface.label }))}
      value={choice[role.id]}
      onchange={(typeface) => { choose(role.id, typeface as Typeface<typeof role.id>); }}
    />
    {#snippet message()}
      {#if problem !== null && index === TEXT_ROLES.length - 1}<p role="alert">{problem}</p>{/if}
    {/snippet}
  </SettingRow>
{/each}
