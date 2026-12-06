import { isRecord, oneOf, str, strings } from './fields';

export type RequestKind = 'command' | 'file_change' | 'tool' | 'question';

export interface Question {
  readonly key: string;
  readonly header: string | null;
  readonly text: string;
  readonly choices: readonly string[];
  readonly many: boolean;
}

/** What a program asks the person, as the program named it (THR-032). */
export interface Ask {
  readonly kind: RequestKind;
  readonly tool: string;
  readonly subject: string;
  readonly diff: string | null;
  readonly sessionRules: readonly string[];
  readonly questions: readonly Question[];
}

const KINDS: readonly string[] = ['command', 'file_change', 'tool', 'question'];

function questionFrom(value: unknown): Question | null {
  if (!isRecord(value)) return null;
  const key = str(value.key);
  const text = str(value.text);
  const choices = strings(value.choices);
  if (key === null || text === null || choices === null) return null;
  return { key, header: str(value.header), text, choices, many: value.many === true };
}

export function askFrom(value: unknown): Ask | null {
  if (!isRecord(value)) return null;
  const kind = oneOf<RequestKind>(value.kind, KINDS);
  const tool = str(value.tool);
  const subject = str(value.subject);
  const sessionRules = strings(value.session_rules) ?? [];
  const questions = Array.isArray(value.questions) ? value.questions.map(questionFrom) : [];
  if (kind === null || tool === null || subject === null || questions.some((each) => each === null)) return null;
  return { kind, tool, subject, diff: str(value.diff), sessionRules, questions: questions as Question[] };
}
