import type { IconName } from '$lib/icons/icons';
import type { Project } from '../api';

/**
 * The logo of each main language that GitHub names (PRO-074). The art is the brand's own (UI-014); a language that is not
 * here shows the logo of git, as a project with no language does.
 */
const LANGUAGE_MARKS: Readonly<Partial<Record<string, IconName>>> = {
  C: 'simple-icons:c',
  'C++': 'simple-icons:cplusplus',
  CSS: 'simple-icons:css',
  Dart: 'simple-icons:dart',
  Dockerfile: 'simple-icons:docker',
  Elixir: 'simple-icons:elixir',
  Go: 'simple-icons:go',
  HTML: 'simple-icons:html5',
  Haskell: 'simple-icons:haskell',
  Java: 'simple-icons:openjdk',
  JavaScript: 'simple-icons:javascript',
  'Jupyter Notebook': 'simple-icons:jupyter',
  Kotlin: 'simple-icons:kotlin',
  Lua: 'simple-icons:lua',
  Nix: 'simple-icons:nixos',
  PHP: 'simple-icons:php',
  Python: 'simple-icons:python',
  Ruby: 'simple-icons:ruby',
  Rust: 'simple-icons:rust',
  Shell: 'simple-icons:gnubash',
  Svelte: 'simple-icons:svelte',
  Swift: 'simple-icons:swift',
  TeX: 'simple-icons:latex',
  TypeScript: 'simple-icons:typescript',
  Vue: 'simple-icons:vuedotjs',
  Zig: 'simple-icons:zig',
};

const GIT: IconName = 'simple-icons:git';

/** What the small box of a project shows: its image, never the letters of its name (PRO-074), and one line of facts. */
export interface ChipFacts {
  readonly mark: IconName;
  readonly line: string;
  /** A place that it deploys to is confirmed. */
  readonly deployed: boolean;
}

export function chipFacts(project: Pick<Project, 'repositories' | 'resources'>, now: Date): ChipFacts {
  const primary = project.repositories[0];
  const language = primary?.primaryLanguage ?? null;
  const age = primary?.lastCommitAt == null ? null : shortAge(primary.lastCommitAt, now);
  return {
    mark: (language === null ? undefined : LANGUAGE_MARKS[language]) ?? GIT,
    line: [language ?? 'No language', age].filter((part) => part !== null).join(' · '),
    deployed: project.resources.some((resource) => resource.state === 'CONFIRMED'),
  };
}

const UNITS = [
  ['y', 365 * 24],
  ['mo', 30 * 24],
  ['w', 7 * 24],
  ['d', 24],
  ['h', 1],
] as const;

/** The time since the last commit in its largest whole unit: "4 h", "2 d", "3 w", "5 mo", "3 y". */
export function shortAge(iso: string, now: Date): string | null {
  const hours = (now.getTime() - Date.parse(iso)) / 3_600_000;
  if (Number.isNaN(hours)) return null;
  for (const [unit, size] of UNITS) {
    if (hours >= size) return `${String(Math.floor(hours / size))} ${unit}`;
  }
  return 'now';
}
