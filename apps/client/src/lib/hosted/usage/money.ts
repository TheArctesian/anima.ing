/** An amount before tax, in the smallest unit of its currency. */
export interface Money {
  readonly minor: number;
  readonly currency: string;
}

/** A currency of the answer: three letters (ISO 4217, any case). */
export const isCurrency = (value: unknown): value is string => typeof value === 'string' && /^[a-zA-Z]{3}$/.test(value);

/** As the page writes an amount of the account: "$4.12". */
export function amountText(value: Money, locale?: string): string {
  const format = new Intl.NumberFormat(locale, { style: 'currency', currency: value.currency });
  const digits = format.resolvedOptions().maximumFractionDigits ?? 2;
  return format.format(value.minor / 10 ** digits);
}
