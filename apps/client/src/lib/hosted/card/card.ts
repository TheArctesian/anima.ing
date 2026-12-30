/** The page of the account where a card is added or changed (HM-T71). The number is typed on the page of the payment processor, never here. */
export const CARD_PAGE = 'https://cloud.anima.ing/account/billing';

/** The member `card` of the answer of the site (`contracts/account-usage.md`, Section 2.2). */
export type CardOnFile =
  | { readonly state: 'saved'; readonly brand: string; readonly last4: string; readonly expiry: { readonly month: number; readonly year: number } | null }
  | { readonly state: 'none' };

/** The row "Payment method" of Settings. */
export interface PaymentRow {
  readonly value: string;
  readonly hint: string | null;
  readonly link: 'Change card' | 'Add a card';
}

const BRANDS: Readonly<Record<string, string>> = {
  visa: 'Visa',
  mastercard: 'Mastercard',
  amex: 'American Express',
  discover: 'Discover',
  diners: 'Diners Club',
  jcb: 'JCB',
  unionpay: 'UnionPay',
  cartes_bancaires: 'Cartes Bancaires',
  unknown: 'Card',
};

const isRecord = (value: unknown): value is Record<string, unknown> => typeof value === 'object' && value !== null;
const isWithin = (value: unknown, low: number, high: number): value is number => typeof value === 'number' && Number.isInteger(value) && value >= low && value <= high;
const isAbsent = (value: unknown): boolean => value === undefined || value === null;

/** `null` when not known: no member, as from an older site, or one of another form. The rest of the answer stands. */
export function parseCard(value: unknown): CardOnFile | null {
  if (value === null) return { state: 'none' };
  if (!isRecord(value)) return null;
  const { brand, last4, exp_month: month, exp_year: year } = value;
  if (typeof brand !== 'string' || !/^[a-z][a-z_ -]{0,31}$/i.test(brand) || typeof last4 !== 'string' || !/^\d{4}$/.test(last4)) return null;
  if (!(isAbsent(month) || isWithin(month, 1, 12)) || !(isAbsent(year) || isWithin(year, 2000, 9999))) return null;
  const expiry = isWithin(month, 1, 12) && isWithin(year, 2000, 9999) ? { month, year } : null;
  return { state: 'saved', brand, last4, expiry };
}

const brandName = (brand: string): string => BRANDS[brand.toLowerCase()] ?? brand.charAt(0).toUpperCase() + brand.slice(1).replaceAll('_', ' ');

/** A card is good to the end of the month that it shows, taken in UTC. */
function expiryHint({ month, year }: { readonly month: number; readonly year: number }, now: Date): string {
  const word = now.getTime() >= Date.UTC(year, month, 1) ? 'Expired' : 'Expires';
  return `${word} ${month.toString().padStart(2, '0')}/${year.toString()}`;
}

export function paymentRow(card: CardOnFile, now: Date): PaymentRow {
  if (card.state === 'none') return { value: 'No card', hint: null, link: 'Add a card' };
  return { value: `${brandName(card.brand)} ending ${card.last4}`, hint: card.expiry === null ? null : expiryHint(card.expiry, now), link: 'Change card' };
}
