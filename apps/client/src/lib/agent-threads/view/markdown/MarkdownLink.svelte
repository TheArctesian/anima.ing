<script lang="ts">
  import { capabilities } from '$lib/platform/platform';
  import { webViewShell } from '$lib/web-interfaces/shell/client-shell';

  const { text, href, title }: { text: string; href: string; title?: string | undefined } = $props();
  let failedLink = $state<string | null>(null);

  async function openLink(event: MouseEvent): Promise<void> {
    if (event.button > 1 || !capabilities().webViewTabs) return;
    event.preventDefault();
    const target = href;
    failedLink = null;
    try {
      await webViewShell().openSystemBrowser(target);
    } catch {
      failedLink = target;
    }
  }
</script>

<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- parsed, absolute HTTP(S) destination -->
<a {href} {title} target="_blank" rel="noopener noreferrer" referrerpolicy="no-referrer" onclick={openLink} onauxclick={openLink}>{text}</a>{#if failedLink === href}<span role="status">The system browser could not open the link.</span>{/if}

<style>
  a {
    overflow-wrap: anywhere;
    text-decoration: underline;
    text-underline-offset: 0.15em;
  }

  [role='status'] {
    display: block;
    margin-block-start: var(--space-1);
    color: var(--status-down-text);
  }

  a:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
  }

  /* Inheriting the paragraph color also overrides the system link color in Firefox. */
  @media not (forced-colors: active) {
    a { color: inherit; }
  }
</style>
