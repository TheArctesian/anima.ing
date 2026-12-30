/** What the monthly usage of a plan is used by (HM-T72): the member `budget.parts` of `contracts/account-usage.md`. */
export type CategoryKind = 'hub' | 'compute' | 'vpn_exit' | 'inference' | 'other';

export interface UsageCategory {
  readonly kind: CategoryKind;
  readonly label: string;
  /** Of the monthly usage of the whole plan, a whole number; it may be above 100. */
  readonly percent: number;
}

/** The order of the rows, and so of their colours: a category keeps its colour when another one comes or goes. */
const LABELS: readonly (readonly [CategoryKind, string])[] = [
  ['hub', 'Extra hubs'],
  ['compute', 'Compute'],
  ['vpn_exit', 'VPN exits'],
  ['inference', 'AI inference'],
  ['other', 'Other'],
];

const isKind = (value: unknown): value is CategoryKind => LABELS.some(([kind]) => kind === value);

/**
 * One category for each kind, with each further hub added into "Extra hubs" and a kind of a newer pool into "Other". A part
 * of another form is left out: the total of the month does not come from here, so it still stands.
 */
export function parseCategories(value: unknown): readonly UsageCategory[] {
  if (!Array.isArray(value)) return [];
  const sums = new Map<CategoryKind, number>();
  for (const part of value as unknown[]) {
    if (typeof part !== 'object' || part === null || !('part' in part) || !('percent' in part)) continue;
    const { part: name, percent } = part;
    if (typeof name !== 'string' || typeof percent !== 'number' || !Number.isSafeInteger(percent) || percent < 0) continue;
    const kind = isKind(name) ? name : 'other';
    sums.set(kind, (sums.get(kind) ?? 0) + percent);
  }
  return LABELS.flatMap(([kind, label]) => {
    const percent = sums.get(kind);
    return percent === undefined ? [] : [{ kind, label, percent }];
  });
}

export const shareText = (percent: number): string => (percent === 0 ? 'Less than 1%' : `${percent.toString()}%`);

/** The width of each category in one bar: of the plan's usage, or of all that was used once that is more. */
export function segments(categories: readonly UsageCategory[]): readonly { readonly kind: CategoryKind; readonly width: number }[] {
  const whole = Math.max(100, categories.reduce((sum, category) => sum + category.percent, 0));
  return categories.map(({ kind, percent }) => ({ kind, width: (percent / whole) * 100 }));
}
