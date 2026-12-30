import { parseCard, type CardOnFile } from '$lib/hosted/card/card';
import { formatBytes } from '$lib/metrics/units';
import { amountText, isCurrency, type Money } from './money';
import { parseMonthly, type MonthlyUsage } from './monthly';

/** From the pool's answer (`contracts/account-usage.md`, HMD-073); the hub holds none of it. */
export interface AccountUsage {
  readonly at: Date;
  /** The month, `YYYY-MM`. */
  readonly month: string;
  readonly plan: { readonly name: string; readonly charged: boolean };
  readonly awakeSeconds: number;
  readonly asleepSeconds: number;
  /** Before tax, in minor units; `null` when the pool gives no prices or nothing is charged. */
  readonly amount: Money | null;
  /** The price of a month of the plan, from the pool's price list (HM-D43); `null` as `amount`, or from a pool without it. */
  readonly price: { readonly running: Money; readonly asleep: Money } | null;
  /** A further hub: it draws on the monthly usage and has no price of its own (R-906). */
  readonly further: boolean;
  /** Another account pays for this hub; never which one. */
  readonly paidByAnother: boolean;
  readonly disk: { readonly limitBytes: number; readonly usedBytes: number | null };
  /** The monthly usage of the account (R-906, HM-T69); `null` from a pool that gives no `budget`, as with its budget switched off. */
  readonly monthly: MonthlyUsage | null;
  readonly owes: boolean;
  /** The card on file (HM-T71); `null` when not known, as from an older site or through the door. */
  readonly card: CardOnFile | null;
  /** Bought in the iPhone or iPad app: Apple charges the plan (mobile plan M5-10). */
  readonly throughApple: boolean;
}

export type UsageAnswer =
  | { readonly state: 'figures'; readonly usage: AccountUsage }
  | { readonly state: 'signed-out' }
  | { readonly state: 'unavailable' };

export const ACCOUNT_PAGE = 'https://cloud.anima.ing/account';

export const ESTIMATE_NOTE = 'So far this month, before tax. This is an estimate, not a bill. Your invoice arrives after the month ends.';
export const NOT_CHARGED = 'Nothing is charged on this plan';
export const NOT_AVAILABLE = 'Not available just now';
export const SIGNED_OUT = 'Sign in to your Anima.ing account to see the figures of your plan.';
export const OWES = 'Your account has an amount due from an earlier month.';

const isRecord = (value: unknown): value is Record<string, unknown> => typeof value === 'object' && value !== null;
const isCount = (value: unknown): value is number => typeof value === 'number' && Number.isSafeInteger(value) && value >= 0;
const isName = (value: unknown): value is string => typeof value === 'string' && value !== '';

interface PoolHub {
  readonly id: string;
  readonly plan: string;
  readonly limitBytes: number;
  readonly usedBytes: number | null;
  readonly monthPrice: { readonly running: number; readonly asleep: number } | null;
  readonly paidByAnother: boolean;
  /** `false` for a further hub, which draws on the monthly usage; a pool before contract 0.8 leaves it out (R-906). */
  readonly included: boolean;
}

/** A pool before HM-D43 sends no `month_price`: that is no price, not a broken answer. */
function monthPrice(value: unknown): PoolHub['monthPrice'] {
  return isRecord(value) && isCount(value.running) && isCount(value.asleep) ? { running: value.running, asleep: value.asleep } : null;
}

function poolHub(value: unknown): PoolHub | undefined {
  if (!isRecord(value) || !isName(value.id) || !isName(value.plan) || !isCount(value.disk_limit_bytes)) return undefined;
  if (value.disk_used_bytes !== null && !isCount(value.disk_used_bytes)) return undefined;
  const [monthly, paidByAnother] = [monthPrice(value.month_price), value.paid_by_another === true];
  const included = value.included !== false;
  return { id: value.id, plan: value.plan, limitBytes: value.disk_limit_bytes, usedBytes: value.disk_used_bytes, monthPrice: monthly, paidByAnother, included };
}

function hubOfPage(value: unknown, hubId: string | undefined): PoolHub | undefined {
  if (!Array.isArray(value)) return undefined;
  const hubs = value.map(poolHub);
  if (hubs.some((hub) => hub === undefined)) return undefined;
  const included = hubs.filter((hub) => hub?.included === true);
  return hubs.find((hub) => hub?.id === hubId) ?? (hubs.length === 1 ? hubs[0] : included.length === 1 ? included[0] : undefined);
}

function seconds(value: unknown): { awake: number; asleep: number } | undefined {
  if (!Array.isArray(value)) return undefined;
  const sums = { awake: 0, asleep: 0 };
  for (const line of value as unknown[]) {
    if (!isRecord(line) || !isCount(line.seconds) || (line.kind !== 'running' && line.kind !== 'asleep')) return undefined;
    if (line.kind === 'running') sums.awake += line.seconds;
    else sums.asleep += line.seconds;
  }
  return sums;
}

const planName = (plan: string): string => plan.charAt(0).toUpperCase() + plan.slice(1);

/** Checks only the members the page uses; others are ignored. */
export function parseUsage(value: unknown, hubId?: string): AccountUsage | undefined {
  if (!isRecord(value) || !isCount(value.until) || typeof value.period !== 'string' || !/^\d{4}-(0[1-9]|1[0-2])$/.test(value.period)) return undefined;
  const [hub, counted] = [hubOfPage(value.hubs, hubId), seconds(value.lines)];
  if (hub === undefined || counted === undefined || !isCount(value.total) || typeof value.prices_set !== 'boolean') return undefined;
  if (!isCurrency(value.currency)) return undefined;
  const [charged, currency] = [hub.plan !== 'free', value.currency.toUpperCase()];
  const priced = charged && value.prices_set;
  const amount = priced ? { minor: value.total, currency } : null;
  const price = priced && hub.monthPrice !== null ? { running: { minor: hub.monthPrice.running, currency }, asleep: { minor: hub.monthPrice.asleep, currency } } : null;
  return {
    at: new Date(value.until * 1000),
    month: value.period,
    plan: { name: planName(hub.plan), charged },
    awakeSeconds: counted.awake,
    asleepSeconds: counted.asleep,
    amount,
    price,
    paidByAnother: hub.paidByAnother,
    further: !hub.included,
    disk: { limitBytes: hub.limitBytes, usedBytes: hub.usedBytes },
    monthly: parseMonthly(value.budget),
    owes: value.owes === true,
    card: parseCard(value.card),
    throughApple: value.paid_through === 'apple',
  };
}

export function hoursText(seconds: number): string {
  const hours = seconds / 3600;
  return hours < 10 ? `${(Math.floor(hours * 10) / 10).toString()} h` : `${Math.floor(hours).toString()} h`;
}

/** A price as the site writes it: "$19", and the cents only when it has some. */
function priceFigure(value: Money, locale?: string): string {
  const format = new Intl.NumberFormat(locale, { style: 'currency', currency: value.currency });
  const digits = format.resolvedOptions().maximumFractionDigits ?? 2;
  if (value.minor % 10 ** digits !== 0) return amountText(value, locale);
  return new Intl.NumberFormat(locale, { style: 'currency', currency: value.currency, minimumFractionDigits: 0, maximumFractionDigits: 0 }).format(value.minor / 10 ** digits);
}

/** One figure when a month asleep costs the same as a month awake, else both (HM-T68). */
export function priceText(value: NonNullable<AccountUsage['price']>, locale?: string): string {
  const running = `${priceFigure(value.running, locale)} a month`;
  const both = value.running.minor === value.asleep.minor ? running : `${running} awake, ${priceFigure(value.asleep, locale)} asleep`;
  return `${both}, plus tax`;
}

const MONTHS = ['January', 'February', 'March', 'April', 'May', 'June', 'July', 'August', 'September', 'October', 'November', 'December'];

const monthName = (year: number, index: number): string => `${MONTHS[index] ?? ''} ${year.toString()}`;

/** `YYYY-MM` as "December 2026", and the month after it. */
function monthNames(month: string): readonly [string, string] {
  const [year, index] = [Number(month.slice(0, 4)), Number(month.slice(5, 7)) - 1];
  return [monthName(year, index), index === 11 ? monthName(year + 1, 0) : monthName(year, index + 1)];
}

export const FURTHER_HUB = 'This hub draws on your monthly usage.';

export const THROUGH_APPLE = 'Paid through Apple.';
export const APPLE_BILLS = 'Apple charges your plan. Change or cancel it in the subscriptions of your Apple Account.';

export const PAID_BY_ANOTHER = 'Another Anima.ing account pays for this hub.';

/** How and when the account is billed: one invoice for each month, made after the month ends (the pool's monthly run). */
export function billingText(usage: AccountUsage): string {
  if (!usage.plan.charged) return NOT_CHARGED;
  if (usage.paidByAnother) return PAID_BY_ANOTHER;
  if (usage.throughApple) return APPLE_BILLS;
  const [month, next] = monthNames(usage.month);
  return `Billed once a month. The invoice for ${month} comes at the start of ${next}.`;
}

export function planDiskText(value: AccountUsage['disk']): string {
  const limit = formatBytes(value.limitBytes);
  if (value.usedBytes === null) return `Limit ${limit}`;
  const share = value.limitBytes === 0 ? 0 : Math.round((value.usedBytes / value.limitBytes) * 100);
  return `${formatBytes(value.usedBytes)} of ${limit} (${share.toString()}%)`;
}

export function figuresTime(at: Date, now: Date): string {
  const minutes = Math.floor((now.getTime() - at.getTime()) / 60_000);
  if (minutes < 1) return 'Figures from just now';
  if (minutes < 60) return `Figures from ${minutes.toString()} min ago`;
  return `Figures from ${at.toLocaleString(undefined, { dateStyle: 'medium', timeStyle: 'short' })}`;
}

/** HMD-072. */
export function hubDataBytes(series: readonly { readonly kind: string; readonly points: readonly { readonly value: number | null }[] }[]): number | null {
  const bytes = series.find((one) => one.kind === 'DISK_BYTES');
  const values = (bytes?.points ?? []).map((point) => point.value).filter((value): value is number => value !== null);
  return values.at(-1) ?? null;
}
