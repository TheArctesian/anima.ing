<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import Field from '$lib/forms/field/Field.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import type { ProjectScript } from '$lib/agent-threads/workspace/project-scripts';
  import type { StepDraft } from '$lib/agent-threads/workspace/workflows';

  interface Props {
    scripts: readonly ProjectScript[];
    busy: boolean;
    problem: string;
    onClose: () => void;
    onSave: (name: string, steps: readonly StepDraft[]) => void;
  }

  const { scripts, busy, problem, onClose, onSave }: Props = $props();
  const formId = $props.id();
  let name = $state('');
  let chosen = $state('');
  let steps = $state<{ key: string; script: ProjectScript }[]>([]);
  const selected = $derived(scripts.find((script) => script.id === chosen));

  function add(): void {
    if (selected === undefined || steps.length >= 8) return;
    steps = [...steps, { key: crypto.randomUUID(), script: selected }];
  }

  function save(event: SubmitEvent): void {
    event.preventDefault();
    if (busy || name.trim() === '' || steps.length === 0) return;
    onSave(name.trim(), steps.map(({ script }) => ({ name: script.name, script: script.id, revision: script.revision })));
  }
</script>

<Modal open={true} title="New workflow" {onClose}>
  <form id={formId} onsubmit={save} aria-busy={busy}>
    <Field label="Workflow name">
      {#snippet children(link)}<Input {...link} bind:value={name} maxlength={160} required disabled={busy} />{/snippet}
    </Field>
    <ol aria-label="Steps in order">
      {#each steps as { key, script } (key)}
        <li>
          <span>{script.name}</span>
          <button type="button" aria-label={`Remove ${script.name}`} disabled={busy} onclick={() => { steps = steps.filter((step) => step.key !== key); }}>Remove</button>
        </li>
      {/each}
    </ol>
    <label for={`${formId}-script`}>Project script</label>
    <div class="add">
      <select id={`${formId}-script`} bind:value={chosen} disabled={busy || steps.length >= 8}>
        <option value="">Choose a script</option>
        {#each scripts as script (script.id)}<option value={script.id}>{script.name}</option>{/each}
      </select>
      <FormButton type="button" disabled={busy || selected === undefined || steps.length >= 8} onclick={add}>Add step</FormButton>
    </div>
    {#if problem !== ''}<p role="alert">{problem}</p>{/if}
  </form>
  {#snippet footer()}
    <FormButton type="button" disabled={busy} onclick={onClose}>Cancel</FormButton>
    <FormButton type="submit" form={formId} tone="primary" disabled={busy || name.trim() === '' || steps.length === 0}>Save workflow</FormButton>
  {/snippet}
</Modal>

<style>
  form {
    display: grid;
    gap: var(--space-3);
  }

  ol {
    margin: 0;
    padding-inline-start: var(--space-5);
  }

  li {
    padding-block: var(--space-1);
  }

  li button {
    margin-inline-start: var(--space-2);
  }

  .add {
    display: flex;
    gap: var(--space-2);
    align-items: center;
  }

  select {
    flex: 1;
    min-inline-size: 0;
    padding: var(--space-2);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-md);
    background: var(--surface-overlay);
    color: var(--text);
    font: inherit;
  }
</style>
