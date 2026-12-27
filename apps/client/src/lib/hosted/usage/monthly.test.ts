import { describe, expect, it } from 'vitest';
import { monthlyRows, parseMonthly } from './monthly';
import { parseUsage } from './usage';
import { POOL_ANSWER, withBudget } from './usage.fixture';

const OFF = 'Extra use costs more than your monthly usage. It goes on your monthly invoice, with your plan. Your hub keeps running either way.';
const ON = ['Extra use', 'On, up to $20.00 a month', 'This month so far: $0.00. It goes on your monthly invoice, with your plan.'];
const OPEN = 'Your hub is included in your plan. Your monthly usage is for what you turn on, such as compute, and starts again on 1 December.';
const PAUSED = 'Just-in-time use, such as compute, is paused until 1 December. Your hub keeps running.';

function rows(budget: Record<string, unknown>): (string | null)[][] {
  const usage = parseMonthly(withBudget(budget).budget);
  if (usage === null) throw new Error('the budget is given');
  return monthlyRows(usage, false, 'en-US').map((row) => [row.label, row.value, row.hint]);
}

describe('the monthly usage of the account (R-906, HM-T69, contracts/account-usage.md Section 2.1)', () => {
  it('gives the rows of each state with the words of the contract, the day in UTC and the amounts as "This month so far"', () => {
    expect(rows({})).toEqual([['Monthly usage', '42% used', OPEN], ON]);
    expect(rows({ used_percent: 0 })[0]?.[1]).toBe('Less than 1% used');
    expect(rows({ used_percent: 85, warning: 80, extra: { on: false, cap: 0, used: 0, currency: 'usd' } })).toEqual([
      ['Monthly usage', '85% used', 'At 100%, just-in-time use, such as compute, pauses until 1 December, unless extra use is on. Your hub keeps running.'],
      ['Extra use', 'Off', OFF],
    ]);
    expect(rows({ used_percent: 100, warning: 100 })[0]?.[1]).toBe('All used');
    expect(rows({ state: 'extra', used_percent: 112, warning: 100, extra: { on: true, cap: 2000, used: 450, currency: 'USD' } })).toEqual([
      ['Monthly usage', 'All used', 'Your monthly usage is used up. Extra use is on: $4.50 so far this month, up to $20.00.'],
      ['Extra use', 'On, up to $20.00 a month', 'This month so far: $4.50. It goes on your monthly invoice, with your plan.'],
    ]);
    expect(rows({ state: 'paused', used_percent: 130, warning: 100, extra: { on: true, cap: 2000, used: 2000, currency: 'usd' } })[0]).toEqual([
      'Monthly usage', 'All used', `${PAUSED} You have reached your cap of extra use, $20.00. To go on now, raise the cap in your account.`,
    ]);
    expect(rows({ state: 'paused', used_percent: 100, warning: 100, extra: { on: false, cap: 0, used: 0, currency: 'usd' } })).toEqual([
      ['Monthly usage', 'All used', `${PAUSED} To go on now, turn on extra use in your account.`],
      ['Extra use', 'Off', OFF],
    ]);
  });

  it('gives only "Monthly usage" on a plan with none, and reads no percentage or extra use there', () => {
    const none = [['Monthly usage', 'None', 'Your plan includes your hub, and no monthly usage for compute, VPN exits or AI inference.']];
    expect(rows({ state: 'no_budget' })).toEqual(none);
    expect(rows({ state: 'no_budget', used_percent: undefined, extra: undefined })).toEqual(none);
  });

  it('shows nothing new with no budget, and "Not available just now" for a bad one, while the rest of the answer stands', () => {
    expect(parseUsage({ ...POOL_ANSWER, budget: undefined })?.monthly).toBeNull();
    const bad = [{ ...POOL_ANSWER, budget: null }, { ...POOL_ANSWER, budget: 'on' }, withBudget({ costs_set: false }), withBudget({ costs_set: undefined }),
      withBudget({ state: 'closed' }), withBudget({ used_percent: -1 }), withBudget({ used_percent: 4.5 }), withBudget({ warning: 50 }),
      withBudget({ warning: undefined }), withBudget({ starts_again: '2026-12-01' }), withBudget({ extra: undefined }),
      withBudget({ extra: { on: 'yes', cap: 2000, used: 0, currency: 'usd' } }), withBudget({ extra: { on: true, cap: 2000, used: 0, currency: 'dollars' } })];
    for (const answer of bad) {
      const usage = parseUsage(answer);
      expect(usage?.amount).toEqual({ minor: 412, currency: 'USD' });
      expect(usage?.monthly && monthlyRows(usage.monthly)).toEqual([{ label: 'Monthly usage', value: 'Not available just now', hint: null }]);
    }
  });
});
