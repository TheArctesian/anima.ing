<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import Select from '$lib/forms/input/Select.svelte';
  import { offeredAndroidImages, type AndroidEmulatorOffer, type simulatorApi } from '../../devices/api';

  const { api, blocked, revision, onRequested }: {
    api: ReturnType<typeof simulatorApi>;
    blocked: boolean;
    revision: number;
    onRequested: () => Promise<void>;
  } = $props();

  let offers = $state<readonly AndroidEmulatorOffer[]>([]);
  let now = $state(Date.now());
  let runtime = $state('');
  let profile = $state('');
  let requestId = $state<string>();
  let asking = $state(false);
  let problem = $state('');
  const images = $derived(offeredAndroidImages(offers, now));
  const profiles = $derived(images.find(({ value }) => value === runtime)?.devices ?? []);
  const selectable = $derived(profiles.some(({ value }) => value === profile));

  $effect(() => {
    if (blocked) return;
    void revision;
    let current = true;
    let readId = 0;
    async function load(): Promise<void> {
      const id = ++readId;
      const result = await api.androidOffers();
      if (current && id === readId) offers = result.ok ? result.value.androidEmulatorOffers : [];
    }
    void load();
    const poll = setInterval(() => void load(), 15_000);
    const expiry = setInterval(() => { now = Date.now(); }, 1000);
    return () => {
      current = false;
      clearInterval(poll);
      clearInterval(expiry);
    };
  });

  async function submit(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (asking || blocked) return;
    const available = offeredAndroidImages(offers, Date.now()).find(({ value }) => value === runtime);
    if (requestId === undefined && available?.devices.some(({ value }) => value === profile) !== true) return;
    requestId ??= crypto.randomUUID();
    asking = true;
    problem = '';
    try {
      const result = await api.requestAndroid(requestId, runtime, profile);
      if (result.ok) {
        requestId = undefined;
        await onRequested();
      } else if (['FORBIDDEN', 'CONFLICT', 'VALIDATION'].includes(result.error.code)) {
        requestId = undefined;
        problem = 'The hub refused this Android emulator request. Check the available images and profiles.';
      } else {
        problem = 'The request may have reached the hub. Retry to check the same request.';
      }
    } finally {
      asking = false;
    }
  }
</script>

{#if !blocked && (images.length > 0 || requestId !== undefined || problem !== '')}
  <form aria-label="Android emulator" onsubmit={(event) => void submit(event)}>
    {#if requestId === undefined}
      <label>Android system image
        <Select bind:value={runtime} disabled={asking} onchange={() => { profile = ''; }}>
          <option value="">Choose an image</option>
          {#each images as image (image.value)}<option value={image.value}>{image.label}</option>{/each}
        </Select>
      </label>
      <label>Emulator hardware profile
        <Select bind:value={profile} disabled={profiles.length === 0 || asking}>
          <option value="">Choose a profile</option>
          {#each profiles as item (item.value)}<option value={item.value}>{item.label}</option>{/each}
        </Select>
      </label>
    {:else}
      <p>{runtime} · {profile}</p>
    {/if}
    {#if problem !== ''}<p role="alert">{problem}</p>{/if}
    <FormButton size="sm" type="submit" tone="primary" disabled={asking || (requestId === undefined && !selectable)}>
      {asking ? 'Requesting…' : requestId === undefined ? 'Request emulator' : 'Retry request'}
    </FormButton>
  </form>
{/if}

<style>
  form, label { display: grid; gap: var(--space-2); }
  form {
    min-inline-size: 0;
    padding: var(--space-3);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-md);
  }
  p { margin: 0; overflow-wrap: anywhere; }
</style>
