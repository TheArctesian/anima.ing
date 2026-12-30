import { parseCategories, type UsageCategory } from './meter/categories';
import { amountText, isCurrency, type Money } from './money';

/** The states of a monthly usage with figures. */
type Counted = 'open' | 'extra' | 'paused';

interface ExtraUse {
  readonly on: boolean;
  /** The cap a month. */
  readonly cap: Money;
  /** The extra use of the month so far. */
  readonly used: Money;
}

/** The member `budget` of the answer of the pool (R-906, HM-T69; `contracts/account-usage.md` Section 2.1). */
export type MonthlyUsage =
  | { readonly state: 'unavailable' }
  | { readonly state: 'no_budget'; readonly startsAgain: Date }
  | {
      readonly state: Counted;
      /** A whole number; it may be above 100. */
      readonly usedPercent: number;
      readonly warning: 80 | 100 | null;
      readonly startsAgain: Date;
      readonly extra: ExtraUse;
      /** What used it, in a fixed order; empty before anything did (HM-T72). */
      readonly categories: readonly UsageCategory[];
    };

export type MonthlyFigures = Extract<MonthlyUsage, { readonly state: Counted }>;

/** A row of Settings after "This month so far": its value, and the hint under its label. */
export interface MonthlyRow {
  readonly label: 'Monthly usage' | 'Extra use';
  readonly value: string;
  readonly hint: string | null;
}

const NOT_AVAILABLE = 'Not available just now';
const NO_BUDGET = 'Your plan includes your hub, and no monthly usage for compute, VPN exits or AI inference.';
const EXTRA_OFF = 'Extra use costs more than your monthly usage. It goes on your monthly invoice, with your plan. Your hub keeps running either way.';
const UNAVAILABLE: MonthlyUsage = { state: 'unavailable' };

const isRecord = (value: unknown): value is Record<string, unknown> => typeof value === 'object' && value !== null;
const isCount = (value: unknown): value is number => typeof value === 'number' && Number.isSafeInteger(value) && value >= 0;
const isCounted = (value: unknown): value is Counted => value === 'open' || value === 'extra' || value === 'paused';
const isWarning = (value: unknown): value is 80 | 100 | null => value === null || value === 80 || value === 100;

function extraUse(value: unknown): ExtraUse | undefined {
  if (!isRecord(value) || typeof value.on !== 'boolean' || !isCount(value.cap) || !isCount(value.used) || !isCurrency(value.currency)) return undefined;
  const currency = value.currency.toUpperCase();
  return { on: value.on, cap: { minor: value.cap, currency }, used: { minor: value.used, currency } };
}

/**
 * `null` with no member `budget`, as from a pool with its budget switched off: nothing new is shown. A `null`, a `budget`
 * of another form or one whose costs are not set is unavailable, and the rest of the answer stands.
 */
export function parseMonthly(value: unknown): MonthlyUsage | null {
  if (value === undefined) return null;
  if (!isRecord(value) || value.costs_set !== true || !isCount(value.starts_again) || !isWarning(value.warning)) return UNAVAILABLE;
  const startsAgain = new Date(value.starts_again * 1000);
  if (value.state === 'no_budget') return { state: 'no_budget', startsAgain };
  const extra = extraUse(value.extra);
  if (!isCounted(value.state) || !isCount(value.used_percent) || extra === undefined) return UNAVAILABLE;
  return { state: value.state, usedPercent: value.used_percent, warning: value.warning, startsAgain, extra, categories: parseCategories(value.parts) };
}

/** The day the monthly usage starts again, in UTC: "1 January". */
export const dayText = (at: Date): string => at.toLocaleDateString('en-GB', { day: 'numeric', month: 'long', timeZone: 'UTC' });

export function usedText(usage: MonthlyFigures): string {
  if (usage.state !== 'open' || usage.usedPercent >= 100) return 'All used';
  return usage.usedPercent === 0 ? 'Less than 1% used' : `${usage.usedPercent.toString()}% used`;
}

/** With `store`, no words tell the person to pay outside the App Store (mobile plan M5-10). */
function usageHint(usage: MonthlyFigures, store: boolean, locale?: string): string {
  const [day, cap, used] = [dayText(usage.startsAgain), amountText(usage.extra.cap, locale), amountText(usage.extra.used, locale)];
  switch (usage.state) {
    case 'paused': {
      const paused = `Just-in-time use, such as compute, is paused until ${day}. Your hub keeps running.`;
      const reached = usage.extra.on ? ` You have reached your cap of extra use, ${cap}.` : '';
      if (store) return `${paused}${reached}`;
      return `${paused}${reached} To go on now, ${usage.extra.on ? 'raise the cap' : 'turn on extra use'} in your account.`;
    }
    case 'extra':
      return `Your monthly usage is used up. Extra use is on: ${used} so far this month, up to ${cap}.`;
    case 'open':
      return usage.warning === 80
        ? `At 100%, just-in-time use, such as compute, pauses until ${day}, unless extra use is on. Your hub keeps running.`
        : `Your hub is included in your plan. Your monthly usage is for what you turn on, such as compute, and starts again on ${day}.`;
  }
}

function extraRow(extra: ExtraUse, locale?: string): MonthlyRow {
  if (!extra.on) return { label: 'Extra use', value: 'Off', hint: EXTRA_OFF };
  const [cap, used] = [amountText(extra.cap, locale), amountText(extra.used, locale)];
  return { label: 'Extra use', value: `On, up to ${cap} a month`, hint: `This month so far: ${used}. It goes on your monthly invoice, with your plan.` };
}

/** "Monthly usage", and "Extra use" unless the plan has no monthly usage; amounts as "This month so far" writes its amount. */
export function monthlyRows(usage: MonthlyUsage, store = false, locale?: string): readonly MonthlyRow[] {
  if (usage.state === 'unavailable') return [{ label: 'Monthly usage', value: NOT_AVAILABLE, hint: null }];
  if (usage.state === 'no_budget') return [{ label: 'Monthly usage', value: 'None', hint: NO_BUDGET }];
  return [{ label: 'Monthly usage', value: usedText(usage), hint: usageHint(usage, store, locale) }, extraRow(usage.extra, locale)];
}
