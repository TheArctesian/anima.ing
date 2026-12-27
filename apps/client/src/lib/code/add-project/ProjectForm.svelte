<script lang="ts">
  import { onDestroy, tick, untrack } from 'svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import Field from '$lib/forms/field/Field.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { LocalProject } from '$lib/agent-threads/projects/projects';
  import { createProject, PROJECT_RECOVERY, projectFields, type ProjectCall } from './create';
  import { inside, type ProjectFormSource } from './sources';

  interface Props {
    source: ProjectFormSource;
    start: string;
    call: ProjectCall;
    onClose: () => void;
    onCreated: (folder: string, projects: readonly LocalProject[]) => void;
  }

  const { source, start, call, onClose, onCreated }: Props = $props();
  let url = $state('');
  let name = $state('');
  let location = $state(untrack(() => start));
  let busy = $state(false);
  let submitted = $state(false);
  let problem = $state<string | null>(null);
  let notice: HTMLParagraphElement | undefined = $state();
  let active = true;
  const cloning = $derived(source === 'url');
  const urlError = $derived(cloning && url.trim() === '' ? 'Enter the repository URL.' : undefined);
  const errors = $derived(projectFields(name, location));
  const destination = $derived(name.trim() === '' ? null : inside(location.trim(), name.trim()));
  const id = $props.id();
  onDestroy(() => { active = false; });

  async function focusNotice(): Promise<void> {
    await tick();
    const alert = notice;
    if (!alert) return;
    alert.focus({ preventScroll: true });
    // Firefox can finish scrolling to the submitted input after focus moves to the alert.
    requestAnimationFrame(() => {
      if (active && document.activeElement === alert) alert.scrollIntoView?.({ block: 'start' });
    });
  }

  async function submit(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (busy) return;
    submitted = true;
    problem = null;
    if (urlError !== undefined || errors.name !== undefined || errors.location !== undefined) {
      const form = event.currentTarget;
      await tick();
      if (form instanceof HTMLFormElement) form.querySelector<HTMLInputElement>('input[aria-invalid="true"]')?.focus();
      return;
    }
    busy = true;
    try {
      const result = await createProject(call, name, location, cloning ? url.trim() : undefined);
      if (!active) return;
      if (result.ok) onCreated(result.folder, result.projects);
      else problem = result.words;
    } catch {
      if (active) problem = `The connection was lost. ${PROJECT_RECOVERY}`;
    } finally { if (active) busy = false; }
    if (active && problem) await focusNotice();
  }
</script>

<Modal open solid reflow title={cloning ? 'Clone Git repository' : 'New project'} onClose={() => { if (!busy) onClose(); }}>
  <form data-code-project-form id={id} onsubmit={submit} novalidate aria-busy={busy}>
    {#if problem}<p role="alert" tabindex="-1" bind:this={notice}>{problem}</p>{/if}
    {#if cloning}
      <Field label="Git URL" constraint="Use an HTTPS URL that works without signing in." error={submitted ? urlError : undefined}>
        {#snippet children(link)}<Input {...link} type="url" bind:value={url} disabled={busy} maxlength={2048} autocomplete="off" spellcheck={false} />{/snippet}
      </Field>
    {:else}
      <p>Create a folder with an empty Git repository on this computer.</p>
    {/if}
    <Field label="Name" error={submitted ? errors.name : undefined}>
      {#snippet children(link)}<Input {...link} bind:value={name} disabled={busy} autocomplete="off" spellcheck={false} />{/snippet}
    </Field>
    <Field label="Location" constraint="An existing folder where the new project will be created." error={submitted ? errors.location : undefined}>
      {#snippet children(link)}<Input {...link} bind:value={location} disabled={busy} autocomplete="off" spellcheck={false} />{/snippet}
    </Field>
    {#if destination && errors.name === undefined && errors.location === undefined}<p class="destination">New folder: <span>{destination}</span></p>{/if}
    <p role="status">{busy ? (cloning ? 'Cloning project…' : 'Creating project…') : ''}</p>
  </form>
  {#snippet footer()}
    <FormButton busy={busy} tone="ghost" onclick={onClose}>Cancel</FormButton>
    <FormButton type="submit" form={id} busy={busy} tone="primary">{cloning ? (busy ? 'Cloning…' : 'Clone project') : (busy ? 'Creating…' : 'Create project')}</FormButton>
  {/snippet}
</Modal>

<style>
  /* Code keeps its window controls above modals, even in a narrow frameless window. */
  @media (max-width: 36rem), (max-height: 28rem) {
    :global(:root[data-titlebar='frameless'] .frame[data-form-reflow]:has([data-code-project-form])) {
      padding-block-start: max(var(--safe-block-start), calc(var(--space-12) + var(--space-1)));
    }
  }

  form {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-4);
    overflow-wrap: anywhere;
  }

  form :global(input) { inline-size: 100%; }
  p { margin: 0; color: var(--text-secondary); }
  .destination { overflow-wrap: anywhere; font-size: var(--text-sm); }
  .destination span { color: var(--text); }
  [role='alert'] {
    color: var(--status-down-text);
    font-size: var(--text-sm);
    scroll-margin-block: var(--space-2);
  }

  [role='alert']:focus-visible { outline: var(--border-focus) solid var(--focus-ring); }
  [role='status']:empty { display: none; }
</style>
