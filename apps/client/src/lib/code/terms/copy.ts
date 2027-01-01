import type { AgentTermsProgram, AgentTermsVerdict } from '$lib/hub/generated/graphql';

// The text of the confirmation: Section 4.19.5 of agent-threads.md owns it. Change both in one commit.

export const AGENT_NAMES: Readonly<Record<AgentTermsProgram, string>> = { claude_code: 'Claude Code', codex: 'Codex', grok: 'Grok', copilot: 'GitHub Copilot', opencode: 'OpenCode' };

export const VERDICTS: Readonly<Record<AgentTermsVerdict, string>> = { allowed: 'Allowed', restricted: 'Restricted', unclear: 'Unclear' };

interface TermsCopy {
  readonly lead: string;
  /** What the person confirms. */
  readonly confirms: readonly string[];
  readonly notes: readonly string[];
}

export const TERMS_COPY: Readonly<Record<AgentTermsProgram, TermsCopy>> = {
  claude_code: {
    lead: 'Anima.ing will start Claude Code on this device with the account signed in here.',
    confirms: [
      'This is your own Claude account, and only you use it through Anima.ing.',
      'You’ll use it within Anthropic’s terms for your plan. Claude plans are meant for one person’s ordinary use; for heavy or unattended runs, Anthropic recommends an API key.',
    ],
    notes: [
      'Anima.ing shows the limits Claude Code reports. If you use reset credits, Anima.ing also reads Claude Code’s saved sign-in on this device to ask Anthropic for them; Anthropic’s terms restrict other apps from doing that. The sign-in stays on this device.',
    ],
  },
  codex: {
    lead: 'Anima.ing will start Codex on this device with the account signed in here.',
    confirms: [
      'This is your own ChatGPT or OpenAI account, and only you use it through Anima.ing.',
      'You won’t start Codex runs from things other people can trigger, such as public issues.',
    ],
    notes: [
      'If you sign Codex in from inside Anima.ing, note that OpenAI documents that kind of sign-in as not meant for commercial or hosted services; an API key, or codex login on this machine, is the safer choice. Your sign-in stays on this device.',
    ],
  },
  grok: {
    lead: 'Anima.ing will start the official grok program on this device with the account signed in here, through xAI’s documented agent interface.',
    confirms: ['This is your own account, and only you use it.'],
    notes: [],
  },
  copilot: {
    lead: 'Anima.ing will start the official copilot program on this device with the account signed in here, through GitHub’s documented agent interface.',
    confirms: [
      'This is your own GitHub account, and only you use it.',
      'If your work or school pays for Copilot, its rules allow this use.',
    ],
    notes: ['GitHub calls this interface a preview, and its terms do not say whether another app may start Copilot.'],
  },
  opencode: {
    lead: 'Anima.ing will start the official opencode program on this device with the provider signed in here, through its documented agent interface.',
    confirms: [
      'The provider account or key is your own, and only you use it.',
      'The rules of that provider allow its use in OpenCode.',
    ],
    notes: ['OpenCode’s free models stay off in Anima, because OpenCode may use what you send them to improve its service.'],
  },
};

/** Who receives what the person sends: the disclosure that App Store guideline 5.1.2(i) asks for. */
export function sharedWith(program: AgentTermsProgram, vendor: string): string {
  return `Your messages, attached files and what ${AGENT_NAMES[program]} reads on this device go to ${vendor}.`;
}

/** `2026-11-29` as "29 Nov 2026" in the words of `locale`. */
export function checkedOn(day: string, locale?: string): string {
  return new Intl.DateTimeFormat(locale, { dateStyle: 'medium', timeZone: 'UTC' }).format(new Date(`${day}T00:00:00Z`));
}
