import { versionForm } from './records';
import type { DesktopInput, SourceBuildApi } from './api';

const definiteRefusal = new Set(['VALIDATION', 'CONFLICT', 'FORBIDDEN', 'UNAUTHENTICATED', 'NOT_FOUND', 'unserved']);

/**
 * One desktop build request (`queueProjectBuild`). A request whose reply was lost stays here, so
 * that the person sends the same request ID again and the hub gives back the job of the first try.
 */
export class DesktopBuilds {
  pending = $state<DesktopInput | null>(null);
  sending = $state(false);
  error = $state('');

  constructor(private api: SourceBuildApi) {}

  selection(repository: string, commit: string | number | null, target: DesktopInput['target'], version: string | number | null) {
    const sha = typeof commit === 'string' ? commit.trim().toLowerCase() : '';
    const wanted = typeof version === 'string' ? version.trim() : '';
    if (!/^[0-9a-f]{40}$/u.test(sha) || !versionForm(wanted)) return null;
    return { repository, recipe: 'DESKTOP_RELEASE', commit: sha, target, version: wanted } as const;
  }

  start(selection: Omit<DesktopInput, 'request'>): Promise<boolean> {
    if (this.sending || this.pending !== null) return Promise.resolve(false);
    this.pending = { ...selection, request: crypto.randomUUID() };
    return this.retry(false);
  }

  discard(): void {
    if (this.sending) return;
    this.pending = null;
    this.error = '';
  }

  async retry(again = true): Promise<boolean> {
    const input = this.pending;
    if (this.sending || input === null) return false;
    this.sending = true;
    this.error = '';
    try {
      const result = await this.api.desktop(input);
      if (result.ok) {
        this.pending = null;
        return true;
      }
      if (!again && definiteRefusal.has(result.error.code)) {
        this.pending = null;
        this.error = result.error.message;
      } else {
        this.error = 'The hub did not confirm the build. Send the same request again.';
      }
      return false;
    } finally { this.sending = false; }
  }
}
