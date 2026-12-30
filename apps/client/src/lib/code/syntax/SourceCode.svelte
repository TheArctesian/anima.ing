<script lang="ts">
  import './palette.css';
  import { highlight } from './highlight';
  import { isPatch, patchLines } from './patch';

  const { text, language, streaming = false, pinSigns = false }: { text: string; language: string; streaming?: boolean; pinSigns?: boolean } = $props();
  const patch = $derived(isPatch(text, language));
  let tokens = $state.raw<Awaited<ReturnType<typeof highlight>>>(null);

  $effect(() => {
    tokens = null;
    if (patch || !language) return;
    const source = text;
    const lang = language;
    let current = true;
    const timer = setTimeout(() => {
      void highlight(source, lang).then(result => {
        if (current) tokens = result;
      });
    }, streaming ? 120 : 0);
    return () => {
      current = false;
      clearTimeout(timer);
    };
  });
</script>

<!-- The source stays text. Only the local grammar supplies colors. -->
{#if patch && text.length <= 128_000}
  {#snippet row(content: string, kind: string)}
    {#if pinSigns && (kind === 'added' || kind === 'removed')}
      <span class="sign">{content[0]}</span><span class="change-text">{content.slice(1)}</span>
    {:else}
      {content}
    {/if}
  {/snippet}
  <span class="patch" class:pinned={pinSigns}>{#each patchLines(text) as line, i (i)}{i ? '\n' : ''}<span class={line.kind}>{@render row(line.content, line.kind)}</span>{/each}</span>
{:else if tokens}
  <span class="syntax">{#each tokens as line, i (i)}{i ? '\n' : ''}{#each line as token, j (j)}<span style:color={token.color}>{token.content}</span>{/each}{/each}</span>
{:else}
  {text}
{/if}

<style>
  .patch { display: block; }

  .patch > span {
    display: inline-block;
    box-sizing: border-box;
    min-inline-size: 100%;
    padding-inline: var(--space-2);
    vertical-align: top;
  }

  /* Keep short and long lines on the same scroll track in unwrapped Markdown. */
  .pinned {
    isolation: isolate;
    display: inline-block;
    vertical-align: top;
    inline-size: 100%;
    min-inline-size: max-content;
  }

  /* A short change stays beside its sign. The row's end still bounds long
     changes so their final columns can scroll into view. */
  .change-text {
    display: inline-block;
    position: sticky;
    inset-inline-start: calc(var(--space-2) + 1.5ch - var(--code-inset));
  }

  .sign {
    position: sticky;
    z-index: var(--layer-sticky);
    inset-inline-start: calc(-1 * var(--code-inset));
    display: inline-block;
    padding-inline: var(--space-2) 0.5ch;
    margin-inline-start: calc(-1 * var(--space-2));
    background: inherit;
    box-shadow: inherit;
  }

  .added {
    background: var(--status-up-tint);
    color: var(--status-up-text);
    box-shadow: inset var(--border-focus) 0 var(--status-up);
  }

  .removed {
    background: var(--status-down-tint);
    color: var(--status-down-text);
    box-shadow: inset var(--border-focus) 0 var(--status-down);
  }

  .file { color: var(--text-secondary); }
  .hunk {
    color: var(--diff-hunk-text);
    background: var(--accent-tint);
  }
</style>
