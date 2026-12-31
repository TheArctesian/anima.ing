import type { AgentThreadLaunchProgram } from '../../api';

interface Vendor {
  readonly name: string;
  /** Anima shows a code that the person enters at the vendor. Without it, the page of the vendor shows the code. */
  readonly givesCode: boolean;
}

export const VENDORS: Readonly<Record<AgentThreadLaunchProgram, Vendor>> = {
  claude_code: { name: 'Anthropic', givesCode: false },
  codex: { name: 'OpenAI', givesCode: true },
};
