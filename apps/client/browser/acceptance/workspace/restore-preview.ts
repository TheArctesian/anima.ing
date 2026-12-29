import { expect, type Locator, type Page } from '@playwright/test';
import { IDS } from '../../gallery/threads/scenario';

const removed = 'const mode = "manual";';
const added = 'const mode = "automatic";';
const patch = [
  '@@ -41,3 +41,3 @@',
  ' export function settings() {',
  '-' + removed,
  '+' + added,
  ' return mode + "' + 'segment/'.repeat(60) + 'end";',
].join('\n');

/** Supply a complete checkpoint. No restore request, including an accidental apply, leaves the fixture. */
export async function installRestorePreview(page: Page) {
  await page.evaluate(({ thread, patch }) => {
    interface Action { call: string; git?: string; thread: string; scope?: { turn?: number }; restore?: string }
    const shell = Reflect.get(window, '__TAURI_INTERNALS__') as {
      invoke: (name: string, args?: { action?: Action }) => Promise<unknown>;
    };
    const invoke = shell.invoke;
    const requests: Action[] = [];
    Reflect.set(window, 'restoreCalls', requests);
    const commit = 'a'.repeat(40);
    const file = { path: 'settings.ts', kind: 'modified', additions: 1, deletions: 1, patch, binary: false };
    const changes = { files: [file], additions: 1, deletions: 1, truncated: false };
    shell.invoke = (name, args) => {
      const action = args?.action;
      if (name !== 'agent_runner_call' || !action) return invoke(name, args);
      if (action.call === 'workspace_changes' && action.thread === thread && action.scope?.turn === 1) {
        return Promise.resolve({ outcome: 'workspace_changes', result: {
          result: 'ready', turns: [1, 2], checkpoint: { turn: 1, commit }, changes,
        } });
      }
      if (action.call !== 'git_v2' || action.git !== 'restore_files') return invoke(name, args);
      requests.push(action);
      if (action.restore !== 'preview') return Promise.reject(new Error('Unexpected file restore write'));
      return Promise.resolve({
        outcome: 'git', result: 'restore_preview', turn: 1, checkpoint: commit, preview: 'b'.repeat(40), changes,
      });
    };
  }, { thread: IDS.talked, patch });
  return () => page.evaluate(() => Reflect.get(window, 'restoreCalls') as unknown[]);
}

export async function expectRestoreRows(diff: Locator) {
  const before = diff.getByRole('row').filter({ hasText: removed });
  const after = diff.getByRole('row').filter({ hasText: added });
  await expect(before.getByRole('cell')).toHaveText(['42', '', '-removed', removed]);
  await expect(after.getByRole('cell')).toHaveText(['', '42', '+added', added]);
  // Resolve the active theme's token values in the same colour space as the rendered cells.
  const tones = await diff.evaluate(node => {
    const swatch = document.createElement('span');
    swatch.hidden = true;
    node.append(swatch);
    try {
      return ['down', 'up'].map(status => {
        swatch.style.color = 'var(--status-' + status + '-text)';
        swatch.style.backgroundColor = 'var(--status-' + status + '-tint)';
        const style = getComputedStyle(swatch);
        return { ink: style.color, tint: style.backgroundColor };
      });
    } finally {
      swatch.remove();
    }
  });
  expect(tones[0]?.ink).not.toBe(tones[1]?.ink);
  expect(tones[0]?.tint).not.toBe(tones[1]?.tint);
  for (const [index, row] of [before, after].entries()) {
    const tone = tones[index];
    if (!tone) throw new Error('Missing diff colour');
    const source = row.getByRole('cell').nth(3);
    await expect.poll(() => source.evaluate(cell => {
      const tokens = Array.from(cell.querySelectorAll('span'));
      const keyword = tokens.find(span => span.textContent?.trim() === 'const');
      const value = tokens.find(span => /manual|automatic/.test(span.textContent ?? ''));
      return !!keyword && !!value && getComputedStyle(keyword).color !== getComputedStyle(value).color;
    })).toBe(true);
    await expect(source).toHaveText(index === 0 ? removed : added);
    await expect(row).toHaveCSS('background-color', tone.tint);
    await expect(row.getByRole('cell').nth(2)).toHaveCSS('color', tone.ink);
  }
}
