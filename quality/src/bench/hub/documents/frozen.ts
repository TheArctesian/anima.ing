// The documents that the client sends, frozen as the input of the harness (see `extract.ts`).
import frozen from "./documents.json" with { type: "json" };
export const DOCUMENTS_COMMIT: string = frozen.commit;
export function documentOf(name: string): string {
  const text = (frozen.documents as Record<string, string | undefined>)[name];
  if (text === undefined) throw new Error(`bench: no frozen document named ${name}; run extract.ts`);
  return text;
}
