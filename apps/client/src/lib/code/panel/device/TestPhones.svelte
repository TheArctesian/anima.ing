<script lang="ts">
  import { onMount } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Select from '$lib/forms/input/Select.svelte';
  import { useHub } from '$lib/hub/context';
  import { enrolledTestPhones, type TestPhone } from '../../test-phones/api';

  interface NodeChoice {
    readonly id: string;
    readonly name: string;
  }

  const { nodes, onChange }: { nodes: readonly NodeChoice[]; onChange: () => void } = $props();
  const api = enrolledTestPhones(useHub());
  const uuid = /^[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}$/iu;
  let rows = $state<readonly TestPhone[]>();
  let panel = $state(false);
  let node = $state('');
  let selection = $state('');
  let remove = $state<TestPhone>();
  let notice = $state('');
  let busy = $state(false);
  let attempt: string | undefined;
  let mounted = false;

  onMount(() => {
    mounted = true;
    void refresh();
    return () => { mounted = false; };
  });

  async function refresh(): Promise<void> {
    const result = await api.read();
    if (mounted && result.ok) rows = result.value.enrolledTestPhones;
  }

  function edit(): void {
    attempt = undefined;
    notice = '';
  }

  async function enroll(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (busy || node === '' || !uuid.test(selection.trim())) return;
    busy = true;
    notice = '';
    const answer = await api.enroll(node, selection.trim(), attempt ??= crypto.randomUUID());
    if (!mounted) return;
    busy = false;
    if (!answer.ok) {
      notice = 'Enrollment could not be confirmed. Retry this selection or get a new reference from the machine.';
      return;
    }
    panel = false;
    node = '';
    selection = '';
    edit();
    notice = 'Test phone enrolled.';
    await refresh();
    onChange();
  }

  async function confirmRemoval(): Promise<void> {
    if (busy || remove === undefined) return;
    busy = true;
    notice = '';
    const answer = await api.remove(remove.id);
    if (!mounted) return;
    busy = false;
    if (!answer.ok || answer.value.removeTestPhone !== remove.id) {
      notice = 'Removal could not be confirmed. Retry to check the same phone.';
      return;
    }
    remove = undefined;
    notice = 'Test phone removed from the pool.';
    await refresh();
    onChange();
  }

  function nodeName(id: string): string {
    return nodes.find((item) => item.id === id)?.name ?? 'Enrolled machine';
  }
</script>

{#if rows !== undefined}
  <section aria-label="Enrolled test phones">
    <h3>Enrolled test phones</h3>
    {#if rows.length === 0}<p>No test phones enrolled.</p>{/if}
    <ul>
      {#each rows as phone (phone.id)}
        <li>
          {phone.platform === 'ANDROID' ? 'Android test phone' : 'iPhone'} · {nodeName(phone.nodeId)}
          <FormButton size="sm" tone="ghost" disabled={busy} onclick={() => (remove = phone)}>Remove</FormButton>
        </li>
      {/each}
    </ul>
    {#if remove !== undefined}
      <p>Remove the selected test phone from the pool and end any active lease?</p>
      <FormButton size="sm" disabled={busy} onclick={() => void confirmRemoval()}>Confirm removal</FormButton>
      <FormButton size="sm" tone="ghost" disabled={busy} onclick={() => (remove = undefined)}>Cancel removal</FormButton>
    {/if}
    {#if panel}
      <form onsubmit={(event) => void enroll(event)}>
        <label>Enrolled machine
          <Select bind:value={node} onchange={edit} disabled={busy}>
            <option value="">Choose a machine</option>
            {#each nodes as machine (machine.id)}<option value={machine.id}>{machine.name}</option>{/each}
          </Select>
        </label>
        <label>Selection reference <input bind:value={selection} oninput={edit} disabled={busy} autocomplete="off" spellcheck="false" /></label>
        <p>Use the reference shown on the selected machine for a connected, trusted test phone. A lease may install apps and create files. Returning a phone removes only what the lease added.</p>
        <FormButton type="submit" size="sm" disabled={busy || node === '' || !uuid.test(selection.trim())}>Confirm enrollment</FormButton>
        <FormButton size="sm" tone="ghost" disabled={busy} onclick={() => (panel = false)}>Close enrollment</FormButton>
      </form>
    {:else}
      <FormButton size="sm" tone="ghost" disabled={busy} onclick={() => (panel = true)}>Enroll test phone</FormButton>
    {/if}
    {#if notice !== ''}<p role="status">{notice}</p>{/if}
  </section>
{/if}

<style>
  h3, p { font-size: inherit; margin-block: var(--space-1); }
  ul { padding-inline-start: var(--space-3); }
  form, label { display: grid; gap: var(--space-2); }
</style>
