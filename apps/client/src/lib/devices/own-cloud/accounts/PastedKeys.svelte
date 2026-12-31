<script lang="ts">
  import Field from '$lib/forms/field/Field.svelte';
  import Input from '$lib/forms/input/Input.svelte';

  interface Props {
    label: string;
    constraint: string;
    /** The whole text, with its lines. It holds secrets: it is never shown, logged or kept in the page (LOG-007). */
    onpasted: (text: string) => void;
  }

  const { label, constraint, onpasted }: Props = $props();
  let taken = $state(false);

  /** A one-line field would join the lines of the text, so the text is read from the paste itself. */
  function paste(event: ClipboardEvent): void {
    const text = event.clipboardData?.getData('text') ?? '';
    event.preventDefault();
    if (text.trim() === '') return;
    taken = true;
    onpasted(text);
  }
</script>

<Field {label} {constraint}>
  {#snippet children(link)}
    <Input {...link} type="password" autocomplete="off" placeholder={taken ? 'Pasted' : 'Paste here'} value="" onpaste={paste} oninput={(event) => { event.currentTarget.value = ''; }} />
  {/snippet}
</Field>
