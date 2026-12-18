import { version } from '$app/environment';
import { shellCapabilities } from '$lib/desktop/capabilities';
import { fetchServedBuild } from '$lib/hub/hub';
import { trackTypedText } from './typed-text';
import { WebBuild } from './web-build.svelte';

/** The watch of the open page, or `null` inside the desktop shell, which has its own updates (UPD-001, UPD-016). */
export function webBuildWatch(liveSessions: () => boolean): WebBuild | null {
  if (shellCapabilities() !== null) return null;
  return new WebBuild({
    own: version,
    served: () => fetchServedBuild(),
    document,
    window,
    typed: trackTypedText(document),
    liveSessions,
    now: Date.now,
    reload: () => {
      location.reload();
    },
    repeat: (run, ms) => {
      const timer = setInterval(run, ms);
      return () => {
        clearInterval(timer);
      };
    },
  });
}
