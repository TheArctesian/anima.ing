// The projects of the hub and what GitHub says of a repository: generated, the same at each run (pure).
import type { Answers } from "../detail/answers.ts";

type Row = Record<string, unknown>;

export const PROJECTS = 200;
/** `PAGE_SIZE` of the client (`lib/projects/api.ts`). */
export const PAGE = 50;
export const GROUPS = 10;
const GROUPED = 40;
const DAY_MS = 86_400_000;
const LANGUAGES = ["Rust", "TypeScript", "Go", "Python", "Swift"];
const KINDS = [["SERVER", "DOCKERFILE", "Dockerfile"], ["CLOUDFLARE", "WRANGLER_CONFIG", "wrangler.toml"], ["VERCEL", "VERCEL_JSON", "vercel.json"]] as const;

const idOf = (kind: number, at: number): string => `0190f${kind}00-0000-7000-8000-${at.toString(16).padStart(12, "0")}`;
export const slugOf = (at: number): string => `project-${String(at).padStart(3, "0")}`;
export const projectId = (at: number): string => idOf(1, at);
export const groupId = (at: number): string => idOf(3, at);
const ago = (hours: number): string => new Date(Date.now() - hours * 3_600_000).toISOString();
const shaOf = (at: number): string => (at + 1).toString(16).padStart(8, "0").repeat(5);

function projectOf(at: number): Row {
  const fullName = `acme/${slugOf(at)}`;
  const [kind, sign, path] = KINDS[at % KINDS.length] ?? KINDS[0];
  const state = at % 5 === 0 ? "FOUND_IN_REPOSITORY" : "CONFIRMED";
  return {
    id: projectId(at), slug: slugOf(at), name: slugOf(at), subjectKey: fullName, syncedAt: ago(1),
    repositories: [{
      id: idOf(2, at), fullName, url: `https://github.com/${fullName}`, defaultBranch: "main", private: at % 2 === 0, archived: false, fork: false, description: `The service ${at} of the shop and its tests.`,
      leftOut: false, gone: false, primaryLanguage: LANGUAGES[at % LANGUAGES.length], stars: at, sizeKib: 900 + at * 37, lastCommitAt: ago(at * 5), commitCount: 300 + at, createdAt: ago(20_000 + at), preview: null,
    }],
    resources: at % 4 === 0 ? [] : [{ id: idOf(4, at), kind, state, foundAt: ago(900), confirmedAt: state === "CONFIRMED" ? ago(800) : null, evidence: [{ sign, path }] }],
  };
}

const read = (): Row => ({ at: new Date().toISOString(), stale: false, problem: null });

/** One page of a connection of `count` rows; its cursor is the number of the next row. */
export function pageOf(count: number, first: number, after: unknown, rowOf: (at: number) => Row): { edges: { node: Row }[]; pageInfo: Row; read: Row } {
  const start = typeof after === "string" ? Number(after) : 0;
  const end = Math.min(count, start + first);
  return { edges: Array.from({ length: end - start }, (_, at) => ({ node: rowOf(start + at) })), pageInfo: { hasNextPage: end < count, endCursor: String(end) }, read: read() };
}

/** 28 days, as the hub counts them. */
function activityOf(repository: unknown): Row {
  const seed = Number.parseInt(String(repository).slice(-4), 16);
  const today = Math.floor(Date.now() / DAY_MS);
  const days = Array.from({ length: 28 }, (_, at) => ({ date: new Date((today - 27 + at) * DAY_MS).toISOString().slice(0, 10), count: (seed * 7 + at * 5) % 11 }));
  return { activity: { partial: false, days }, edges: [], pageInfo: { hasNextPage: true }, read: read() };
}

/** The list of projects, their groups and their activity; a project that moved stays in its new group. */
export function listAnswers(): Answers {
  const groupOf = new Map(Array.from({ length: GROUPED }, (_, at) => [projectId(at), groupId(at % GROUPS)]));
  return {
    Projects: ({ leftOut, first, after }) => ({ projects: { languages: LANGUAGES, ...pageOf(leftOut === true ? 0 : PROJECTS, Number(first), after, projectOf) } }),
    Project: ({ slug }) => ({ project: projectOf(Number(String(slug).slice(-3))) }),
    ProjectActivity: ({ a, b, c, d, second, third, fourth }) => ({
      a: activityOf(a), ...(second === true ? { b: activityOf(b) } : {}), ...(third === true ? { c: activityOf(c) } : {}), ...(fourth === true ? { d: activityOf(d) } : {}),
    }),
    SharedProjectGroups: () => ({
      projectGroups: Array.from({ length: GROUPS }, (_, at) => ({ id: groupId(at), name: `Group ${at}`, projectIds: [...groupOf].filter(([, group]) => group === groupId(at)).map(([project]) => project) })),
    }),
    MoveSharedProjects: ({ projects, group }) => {
      for (const project of projects as string[]) groupOf.set(project, String(group));
      return { setProjectsGroup: true };
    },
  };
}

/** Issues, pull requests and runs of the repository. */
export const WORK = 100;
export const COMMITS = 330;
export const BRANCHES = 100;
export const RELEASES = 20;

const PASSED = { state: "PASSED", passed: 12, failed: 0, pending: 0, failing: [] };
const FAILED = { state: "FAILED", passed: 10, failed: 2, pending: 0, failing: ["lint", "test"] };

const issueOf = (repository: unknown) => (at: number): Row => ({
  repository, number: 1000 - at, title: `The list of devices loses its place after step ${at}`, open: true, closeReason: null, authorLogin: `person-${at % 9}`, labels: ["bug", `area-${at % 6}`], assignees: [],
  comments: at % 7, updatedAt: ago(at * 3), url: `https://github.com/acme/web/issues/${1000 - at}`, body: "Steps to see it, and what the page shows.", bodyCut: false,
});

const pullOf = (repository: unknown) => (at: number): Row => ({
  repository, number: 2000 - at, title: `Read the rows of part ${at} in one statement`, state: "OPEN", draft: at % 8 === 0, authorLogin: `person-${at % 9}`, headBranch: `fix/part-${at}`, headSha: shaOf(at), baseBranch: "main",
  fromFork: at % 10 === 9, headRepository: "acme/web", labels: [], updatedAt: ago(at * 2), url: `https://github.com/acme/web/pull/${2000 - at}`,
  mergeability: at % 4 === 0 ? { state: "UNSTABLE", canMerge: false } : { state: "CLEAN", canMerge: true }, checks: at % 4 === 0 ? FAILED : PASSED,
});

/** All of them ended: a run that works makes the page read the list again each some seconds. */
const runOf = (repository: unknown) => (at: number): Row => ({
  repository, id: String(9000 - at), name: at % 2 === 0 ? "Gates" : "Deploy", runNumber: 900 - at, event: "push", status: "COMPLETED", conclusion: at % 5 === 0 ? "FAILURE" : "SUCCESS", branch: `fix/part-${at}`, headSha: shaOf(at),
  commitTitle: `Read the rows of part ${at} in one statement`, actorLogin: `person-${at % 9}`, fromFork: false, createdAt: ago(at), url: `https://github.com/acme/web/actions/runs/${9000 - at}`, rerunnable: true, failedJobsRerunnable: at % 5 === 0, cancellable: false,
});

/** Newest first: each third commit merges a branch of two, and each branch starts up to 24 commits earlier, so some lanes run side by side. */
export function parentsOf(at: number): number[] {
  const step = at % 3;
  const parents = step === 0 ? [at + 3, at + 1] : step === 1 ? [at + 1] : [at + 1 + 3 * (1 + (Math.floor(at / 3) % 8))];
  return parents.filter((parent) => parent < COMMITS);
}

const commitOf = (at: number): Row => ({
  sha: shaOf(at), parents: parentsOf(at).map(shaOf), title: at % 3 === 0 ? `Merge branch fix/part-${at}` : `Read the rows of part ${at} in one statement`, authorName: `Person ${at % 9}`, authorLogin: `person-${at % 9}`,
  committedAt: ago(at * 1.5), url: `https://github.com/acme/web/commit/${shaOf(at)}`,
});

const releaseOf = (at: number): Row => ({
  id: String(at), tag: `v1.${RELEASES - at}.0`, name: `Release ${RELEASES - at}`, draft: false, prerelease: at % 6 === 5, publishedAt: ago(at * 170), createdAt: ago(at * 170), url: `https://github.com/acme/web/releases/v1.${RELEASES - at}.0`,
});

/** What the tabs Work and History read of a repository. */
export function forgeAnswers(): Answers {
  return {
    ProjectAccess: ({ slug }) => ({ project: { repositories: [{ id: idOf(2, Number(String(slug).slice(-3))), access: "READY" }] } }),
    ForgeIssues: ({ repository, after }) => ({ issues: pageOf(WORK, 30, after, issueOf(repository)) }),
    ForgePullRequests: ({ repository, after }) => ({ pullRequests: { ...pageOf(WORK, 20, after, pullOf(repository)), mergeMethods: ["MERGE", "SQUASH"] } }),
    ForgeWorkflowRuns: ({ repository, after }) => ({ workflowRuns: pageOf(WORK, 20, after, runOf(repository)) }),
    ForgeCommits: ({ after }) => ({ commits: pageOf(COMMITS, 30, after, commitOf) }),
    ForgeReleases: ({ after }) => ({ repositoryReleases: pageOf(RELEASES, 20, after, releaseOf) }),
    ForgeBranches: ({ after }) => ({ branches: pageOf(BRANCHES, 100, after, (at) => ({ name: at === 0 ? "main" : `fix/part-${at}`, sha: shaOf(at), protected: at === 0, default: at === 0 })) }),
  };
}
