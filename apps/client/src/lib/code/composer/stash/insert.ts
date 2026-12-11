import { LIMITS } from '../attachments/attach';

interface PromptEditor {
  replace: (start: number, end: number, text: string) => void;
  focus: () => void;
}

export function insertSavedPrompt(editor: PromptEditor | undefined, draft: string, text: string): boolean {
  if (editor === undefined) return false;
  const end = draft.length;
  const insertion = end === 0 ? text : '\n\n' + text;
  if (end + insertion.length > LIMITS.promptChars) return false;
  editor.replace(end, end, insertion);
  editor.focus();
  return true;
}
