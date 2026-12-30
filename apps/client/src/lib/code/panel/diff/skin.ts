import type { registerCustomTheme } from '@pierre/diffs';
import type { ThemeRegistration } from 'shiki';

/**
 * The skin of Anima on the diff library of T3 Code (`@pierre/diffs`). The library draws inside a shadow root and reads
 * its look from CSS variables; the custom properties of the page pass into a shadow root, so each value here is a token
 * of Anima. For an added or a removed line the library mixes the colour given here into the surface (12% in the
 * light, 20% in the dark), so the value is the status colour itself and not a tint of it. The list of variables is the one that T3 Code overrides (`lib/diffRendering.ts`).
 */
export const DIFF_SKIN = `
:host,
[data-diffs-header],
[data-diff],
[data-file],
[data-error-wrapper],
[data-virtualizer-buffer] {
  --diffs-header-font-family: var(--font-ui) !important;
  --diffs-font-family: var(--font-mono) !important;
  --diffs-font-size: var(--text-sm) !important;
  --diffs-bg: var(--surface-base) !important;
  --diffs-light-bg: var(--surface-base) !important;
  --diffs-dark-bg: var(--surface-base) !important;
  --diffs-token-light-bg: transparent;
  --diffs-token-dark-bg: transparent;
  --diffs-fg-number-override: var(--text-secondary);
  --diffs-bg-context-override: var(--surface-base);
  --diffs-bg-hover-override: var(--surface-hover);
  --diffs-bg-separator-override: var(--surface-sunken);
  --diffs-bg-buffer-override: var(--surface-sunken);
  --diffs-addition-color-override: var(--status-up-text);
  --diffs-deletion-color-override: var(--status-down-text);
  --diffs-bg-addition-override: var(--status-up-text);
  --diffs-bg-addition-number-override: var(--status-up-text);
  --diffs-bg-deletion-override: var(--status-down-text);
  --diffs-bg-deletion-number-override: var(--status-down-text);
  --diffs-bg-selection-override: var(--surface-selected);
  background-color: var(--surface-base) !important;
}
`;

export const DIFF_THEMES = { dark: 'anima-diff-nord', light: 'anima-diff-github-light' } as const;

// Shiki resolves the CSS variable at paint time, including inside the library's shadow root.
// Keep the bundled rules for every other token and the library's added and deleted line colours.
function withComments(name: string, base: ThemeRegistration): ThemeRegistration {
  const scope = ['comment', 'punctuation.definition.comment', 'punctuation.start.definition.comment',
    'punctuation.end.definition.comment', 'string.comment'];
  const settings = [...(base.settings ?? base.tokenColors ?? []), { scope, settings: { foreground: 'var(--text-secondary)' } }];
  return { ...base, name, settings };
}

let registered = false;

/** All visible files share the library's registry, even when the view switches layout. */
export function registerDiffThemes(register: typeof registerCustomTheme): void {
  if (registered) return;
  register(DIFF_THEMES.dark, async () => withComments(DIFF_THEMES.dark, (await import('shiki/themes/nord.mjs')).default));
  register(DIFF_THEMES.light, async () => withComments(DIFF_THEMES.light, (await import('shiki/themes/github-light.mjs')).default));
  registered = true;
}
