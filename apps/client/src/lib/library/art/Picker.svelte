<script lang="ts">
  import { canonical } from '../catalogue';
  import { resize } from './images';
  let {
    photo = $bindable(),
    lookupCode = $bindable(),
    busy = $bindable(),
    error = $bindable(),
    isbn,
  }: { photo?: Blob; lookupCode: string; busy: boolean; error: string; isbn?: string | null } = $props();
  let preview = $state('');
  $effect(() => {
    if (!photo) {
      preview = '';
      return;
    }
    const url = URL.createObjectURL(photo);
    preview = url;
    return () => URL.revokeObjectURL(url);
  });
  async function selectCover(file?: File) {
    if (!file) return;
    busy = true;
    try {
      photo = await resize(file);
      lookupCode = '';
      error = '';
    } catch {
      error = 'Choose a readable cover photo.';
    } finally {
      busy = false;
    }
  }
</script>

<fieldset>
  <legend>Edition cover</legend>
  <label>
    Choose your own cover<input
      type="file"
      accept="image/*"
      disabled={busy}
      onchange={(e) => selectCover(e.currentTarget.files?.[0])}
    />
  </label>
  {#if preview && (!lookupCode || lookupCode === canonical(isbn))}
    <img class="preview" src={preview} alt="Cover to save for this edition" />
    <button
      type="button"
      onclick={() => {
        photo = undefined;
        lookupCode = '';
      }}
    >
      Discard new cover
    </button>
  {/if}
  <p>Look up an ISBN for the Open Library cover. A new cover will appear on all copies of this edition.</p>
</fieldset>
