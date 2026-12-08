import { declarations } from './css.ts';
import { GENERATED_NOTICE, type Palette, type Token } from './model.ts';

/** The roles that the installed local console reads. It is a fixed dark Graphite screen (OS3-R19). */
const CONSOLE_TOKENS = new Set([
  'surface-sunken', 'surface-base', 'surface-raised', 'surface-overlay',
  'border-subtle', 'border-strong', 'text', 'text-secondary', 'text-tertiary',
  'accent', 'on-accent', 'danger', 'status-up-text', 'status-down-text', 'status-warning-text', 'scrim',
  'space-1', 'space-2', 'space-3', 'space-4', 'space-5', 'space-6', 'space-8', 'space-10', 'space-12', 'space-16',
  'radius-md', 'border-thin', 'border-focus', 'icon-sm', 'icon-md', 'icon-lg',
  'control-sm', 'control-md', 'control-lg', 'target-min-desktop', 'target-min-touch', 'content-form', 'content-page',
  'text-xs', 'text-sm', 'text-md', 'text-lg', 'text-xl', 'text-2xl', 'text-display',
  'leading-tight', 'leading-normal', 'tracking-tight', 'weight-regular', 'weight-medium',
  'font-ui', 'font-mono', 'duration-press', 'duration-fast', 'duration-base', 'ease-enter',
]);

/** The default palette's dark roles with resolved values: the console page has no light appearance. */
export function renderConsoleTokens(tokens: readonly Token[], palettes: readonly Palette[]): string {
  const roles = palettes.find((palette) => palette.default)?.id;
  const used = tokens.filter((token) => CONSOLE_TOKENS.has(token.name) && (token.palette === undefined || token.palette === roles));
  const lines = used.flatMap((token) => declarations({ ...token, source: token.value }).map(([name, css]) => `  ${name}: ${css};`));
  return [`/* ${GENERATED_NOTICE} */`, ':root {', ...lines, '}', ''].join('\n');
}
