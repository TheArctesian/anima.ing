import type { MachineCheck } from './api';

type Check = MachineCheck['checks'][number];

export interface CheckRow {
  readonly id: string;
  readonly title: string;
  readonly words: string;
  readonly tone: 'good' | 'bad' | 'unsure';
  readonly help: string | null;
}

const LOOK: Readonly<Partial<Record<string, Pick<CheckRow, 'words' | 'tone'>>>> = {
  OK: { words: 'OK', tone: 'good' },
  PROBLEM: { words: 'Problem', tone: 'bad' },
  COULD_NOT_CHECK: { words: 'Could not check', tone: 'unsure' },
  OUT_OF_DATE: { words: 'Out of date', tone: 'unsure' },
};
/** Also for a state that a later hub adds: never OK. */
const UNKNOWN = { words: 'Unknown', tone: 'unsure' } as const;
const ORDER: readonly CheckRow['tone'][] = ['bad', 'unsure', 'good'];

function row(check: Check): CheckRow {
  const look = LOOK[check.state] ?? UNKNOWN;
  // The link goes to the page of the person's browser, so only an address of the web is one.
  const help = look.tone !== 'good' && check.help?.startsWith('https://') === true ? check.help : null;
  return { id: check.id, title: check.title, ...look, help };
}

/** Problems first, then what nobody knows, then OK; the order of the device inside each. */
export function checkRows(report: MachineCheck): readonly CheckRow[] {
  const rows = report.checks.map(row);
  return ORDER.flatMap((tone) => rows.filter((one) => one.tone === tone));
}
