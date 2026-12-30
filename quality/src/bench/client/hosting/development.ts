// S42: the pages Projects and Builds of Hosting with 100 projects in the list: their opening, a search, a project and a build (`--seed projects`).
import type { Answers } from "../detail/answers.ts";
import { clicks, walkCommand, type Walk } from "../detail/steps.ts";
import { ENTRY } from "./catalogue.ts";
import { INSPECTOR, sectionLink } from "./fleet.ts";

/** `PAGE_SIZE` of the client, and the jobs that it asks for. */
const PAGE = 50;
const BUILDS = 20;
/** The builds of a project in its inspector. */
const RECENT = 3;
const STATES = ["DONE", "DONE", "RUNNING", "FAILED", "QUEUED"];

function buildOf(at: number, projectId: unknown): Record<string, unknown> {
  const createdAt = new Date(Date.UTC(2026, 11, 20) - at * 3_600_000).toISOString();
  const state = STATES[at % STATES.length];
  return {
    id: `00000000-0000-7000-8000-0000000002${String(at).padStart(2, "0")}`, projectId, repository: "bench-owner-0/repository-1", type: "build", state, attempt: 1,
    deviceId: null, placement: null, reason: state === "FAILED" ? "exit_code" : null, createdAt, claimedAt: createdAt, endedAt: state === "DONE" ? createdAt : null,
    build: { recipe: "source_image_v1", commit: at.toString(16).padStart(40, "a"), target: "linux_arm64", version: null },
  };
}

const buildAnswers = (): Answers => ({
  ProjectBuildList: ({ project }) => ({ jobs: { pageInfo: { hasNextPage: false, endCursor: null }, nodes: Array.from({ length: BUILDS }, (_, at) => buildOf(at, project)) } }),
});

const ROW = ".development button.columns";
const rows = (condition: string): string => `() => { const found = document.querySelectorAll('${ROW}').length; return ${condition}; }`;

const developmentWalk = (): Walk => ({
  metric: "s42-hosting-development",
  path: "/hosting/catalogue",
  ready: ENTRY,
  answers: buildAnswers(),
  steps: [
    { name: "projects_open", act: clicks(sectionLink("/hosting/projects")), from: "clicked", shown: rows(`found === ${PAGE}`) },
    { name: "projects_more", act: clicks('.development button:has-text("More projects")'), from: "clicked", shown: rows(`found === ${2 * PAGE}`) },
    { name: "projects_search", act: (page) => page.fill('.development input[aria-label="Find a project"]', "project-001"), from: "typed", shown: rows("found === 10") },
    { name: "project_choose", act: clicks(ROW), from: "clicked", shown: `() => document.querySelectorAll('${INSPECTOR} dl dt code').length === ${RECENT}` },
    { name: "builds_open", before: (page) => page.keyboard.press("Escape"), act: clicks(sectionLink("/hosting/builds")), from: "clicked", shown: rows(`found === ${BUILDS}`) },
    { name: "build_choose", act: clicks(ROW), from: "clicked", shown: `() => document.querySelector('${INSPECTOR} dl') !== null` },
  ],
  notes: ["460 projects of the hub's own database in pages of 50; the 20 builds of a project are answered by the harness"],
});

export const s42HostingDevelopment = walkCommand(18482, developmentWalk);
