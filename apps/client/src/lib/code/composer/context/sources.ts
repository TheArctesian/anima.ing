export type ContextSource = 'files' | 'changes' | 'terminal';

export interface ContextSources {
  readonly offered: readonly ContextSource[];
  readonly open: (source: ContextSource) => void;
}
