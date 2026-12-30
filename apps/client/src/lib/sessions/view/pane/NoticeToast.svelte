<script lang="ts">
  import Toast from '$lib/nav/notices/Toast.svelte';
  import { noticeOnScreen } from './notice.svelte';

  /** The message of the session on screen: a toast, so the bar of the session stays in use. */
  const notice = $derived(noticeOnScreen.current);
  const message = $derived(notice?.message);
</script>

<Toast tone="warning" title={message?.title ?? null} action={message?.action} dismiss={() => notice?.dismiss()}>
  {#if message?.line !== undefined}<span>{message.line}</span>{/if}
</Toast>
