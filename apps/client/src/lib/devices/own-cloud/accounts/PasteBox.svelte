<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import Icon from '$lib/icons/Icon.svelte';

  interface Props {
    label: string;
    hint: string;
    busy: boolean;
    /** The provider or the hub refused the last paste. */
    failed: boolean;
    /** The whole text, with its lines. It holds secrets: it is never shown, logged or kept in the page (LOG-007). */
    onpasted: (text: string) => void;
    /** Called for each typed character, when a person can type the value. */
    ontyped?: ((text: string) => void) | undefined;
  }

  const { label, hint, busy, failed, onpasted, ontyped }: Props = $props();
  const id = $props.id();
  let field: HTMLInputElement;
  let taken = $state(false);
  let blocked = $state(false);
  const good = $derived(taken && !failed);

  function take(text: string): void {
    if (text.trim() === '') return;
    taken = true;
    blocked = false;
    field.value = '';
    onpasted(text);
  }

  /** A one-line field would join the lines of the text, so the text is read from the paste itself. */
  function paste(event: ClipboardEvent): void {
    event.preventDefault();
    take(event.clipboardData?.getData('text') ?? '');
  }

  /** One press takes the text. When the system does not permit it, the person pastes in the field. */
  async function read(): Promise<void> {
    const text = await navigator.clipboard?.readText().catch(() => undefined);
    if (text === undefined || text.trim() === '') {
      blocked = true;
      field.focus();
    } else take(text);
  }
</script>

<div class="box" class:taken={good}>
  <span class="mark"><Icon name={good ? 'carbon:checkmark-filled' : 'carbon:paste'} size="lg" /></span>
  <div class="words">
    <label for={id}>{label}</label>
    <input {id} bind:this={field} type="password" autocomplete="off" autocapitalize="off" spellcheck="false" placeholder={good ? 'Pasted' : 'Paste here'} aria-describedby="{id}-hint" onpaste={paste} oninput={(event) => { if (ontyped === undefined) event.currentTarget.value = ''; else ontyped(event.currentTarget.value); }} />
  </div>
  <FormButton icon="carbon:paste" size="lg" {busy} onclick={() => void read()}>Paste</FormButton>
  <p id="{id}-hint" role="status">{busy ? 'Testing it…' : blocked ? 'Paste in the field with the keyboard or a long press.' : hint}</p>
</div>

<style>
  .box {
    container-type: inline-size;
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--space-2) var(--space-3);
    padding: var(--space-4);
    border: var(--border-focus) dashed var(--border-strong);
    border-radius: var(--radius-panel);
    background: var(--surface-base);
  }

  .box:focus-within {
    border-color: var(--accent);
  }

  .mark {
    color: var(--accent);
  }

  .taken .mark {
    color: var(--status-up);
  }

  .words {
    display: grid;
    min-inline-size: 0;
  }

  label {
    font-weight: var(--weight-medium);
    overflow-wrap: anywhere;
  }

  input {
    inline-size: 100%;
    min-inline-size: 0;
    min-block-size: var(--control-sm);
    padding: 0;
    border: 0;
    outline: none;
    background: none;
    color: var(--text);
    font: inherit;
    font-size: var(--text-sm);
  }

  p {
    grid-column: 1 / -1;
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }
</style>
