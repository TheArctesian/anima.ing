<script lang="ts">
  import Icon from '$lib/icons/Icon.svelte';
  import type { SessionTunnel } from '../../../tunnel/guacamole/tunnel';

  const { client }: { client: Pick<SessionTunnel['client'], 'sendKeyEvent'> } = $props();
  let active = $state(false);
  const cue = $derived(active ? 'Typing' : 'Type');
  const BACKSPACE = 0xff08;
  const ENTER = 0xff0d;
  const UNICODE = 0x01000000;

  function key(value: number): void {
    client.sendKeyEvent(1, value);
    client.sendKeyEvent(0, value);
  }

  function entered(event: Event): void {
    if (event instanceof InputEvent && event.isComposing) return;
    const field = event.currentTarget;
    if (!(field instanceof HTMLInputElement)) return;
    const text = field.value;
    field.value = '';
    for (const character of text) {
      const point = character.codePointAt(0);
      if (point === undefined || point < 0x20 || (point >= 0x7f && point < 0xa0)) continue;
      key(point < 0x100 ? point : UNICODE + point);
    }
  }

  function edit(event: InputEvent): void {
    if (event.inputType === 'insertFromPaste' || event.inputType === 'insertFromDrop') {
      event.preventDefault();
      return;
    }
    if (event.isComposing) return;
    if (event.inputType === 'deleteContentBackward' || event.inputType === 'insertLineBreak') {
      event.preventDefault();
      key(event.inputType === 'deleteContentBackward' ? BACKSPACE : ENTER);
    }
  }

  function control(event: KeyboardEvent): void {
    if (event.isComposing || (event.key !== 'Enter' && event.key !== 'Backspace')) return;
    event.preventDefault();
    key(event.key === 'Enter' ? ENTER : BACKSPACE);
  }
</script>

<div class="typing">
  <input
    type="text"
    aria-label="Type on remote computer"
    placeholder={cue}
    onfocus={() => { active = true; }}
    onblur={() => { active = false; }}
    autocomplete="off"
    autocapitalize="none"
    spellcheck="false"
    onbeforeinput={edit}
    oninput={entered}
    onkeydown={control}
    onpaste={(event) => event.preventDefault()}
    ondrop={(event) => event.preventDefault()}
  />
  <span aria-hidden="true"><Icon name="carbon:keyboard" /><strong>{cue}</strong></span>
</div>

<style>
  /* A field of the bar, not a row of its own. iOS enlarges the page on focus when a field's text is under 16 px. */
  .typing {
    position: relative;
    container-type: inline-size;
    flex: 1;
    min-inline-size: var(--target-min-touch);
  }

  span {
    position: absolute;
    inset-block: 0;
    inset-inline-start: var(--space-3);
    display: grid;
    place-items: center;
    color: var(--accent);
    pointer-events: none;
  }

  input {
    box-sizing: border-box;
    inline-size: 100%;
    block-size: var(--target-min-touch);
    padding-inline: calc(var(--space-5) + var(--icon-md)) var(--space-2);
    font: inherit;
    font-size: var(--text-lg);
    color: var(--text);
    caret-color: var(--accent);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-panel);
    background: var(--accent-tint);
  }

  :global([data-vnc-tools].docked) input:where(:not(:focus)) {
    background: var(--surface-raised);
    border-color: var(--border-subtle);
  }

  :global([data-vnc-tools].docked) input {
    border-radius: var(--radius-panel);
  }

  input::placeholder { color: transparent; }
  input:placeholder-shown { caret-color: transparent; }

  /* The cue stays centred across typefaces. IME composition owns the field. */
  input:placeholder-shown + span {
    inset-inline: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-2);
  }

  strong {
    color: var(--text);
    font-weight: inherit;
    font-size: var(--text-lg);
  }

  input:not(:placeholder-shown) + span strong { display: none; }

  input:focus {
    background: var(--surface-selected);
    outline: var(--border-focus) solid var(--accent);
    outline-offset: calc(-1 * var(--border-focus));
  }

  /* Align the live caret and the first composing character with the cue. */
  @container (inline-size >= 7rem) {
    :global([data-vnc-tools].docked) input:placeholder-shown + span {
      inset-inline-start: var(--space-3);
      justify-content: flex-start;
      gap: var(--space-2);
    }

    :global([data-vnc-tools].docked) input:placeholder-shown + span strong {
      padding-inline-start: var(--space-1);
      color: var(--text-secondary);
    }

    :global([data-vnc-tools].docked) input:focus:placeholder-shown {
      caret-color: var(--accent);
    }

    :global([data-vnc-tools].docked) input:focus + span strong { color: var(--text); }
  }

  /* Keep the keyboard visible after tapping. Give composition text the whole field. */
  @container (inline-size < 7rem) {
    input {
      padding-inline: var(--space-1);
      text-align: center;
    }

    strong { display: none; }
    input:focus:placeholder-shown + span::after {
      content: '';
      position: absolute;
      inset-block-end: var(--space-1);
      inline-size: var(--space-3);
      block-size: var(--border-focus);
      background: currentColor;
      border-radius: var(--radius-pill);
    }
    input:not(:placeholder-shown) + span { display: none; }
  }
</style>
