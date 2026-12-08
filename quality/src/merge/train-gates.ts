// These are the jobs consumed by the gates workflow's final check, plus that check itself.
const REQUIRED = new Set(["base", "rust-lint", "rust-build", "rust-test", "go", "bun", "macos", "passed"]);

/** GitHub names each part of a matrix job `job (value)`, for example `rust-test (2)` (B8x). */
function jobOf(name: string): string {
  return name.replace(/ \([^()]*\)$/, "");
}

export interface GateJob {
  name: string;
  databaseId: number;
  status: string;
  conclusion: string | null;
  steps: { conclusion: string | null }[];
}

interface GateFailure {
  failedJob: string;
  interruptedJob?: number;
}

export function failedGate(jobs: GateJob[]): GateFailure | undefined {
  const ended = jobs.filter((job) => REQUIRED.has(jobOf(job.name)) && job.status === "completed");
  const failed = ended.filter((job) => job.conclusion === "failure");
  const job = failed.find((one) => one.name !== "passed") ?? failed[0];
  if (job === undefined) return undefined;

  // GitHub reruns dependent jobs too. A failed base would repeat the whole train.
  const otherFailure = ended.some((one) => one !== job && one.name !== "passed" && one.conclusion !== "success" && one.conclusion !== "skipped");
  const failedStep = job.steps.some((step) => step.conclusion === "failure");
  return job.name === "base" || otherFailure || failedStep
    ? { failedJob: job.name }
    : { failedJob: job.name, interruptedJob: job.databaseId };
}

export interface JobAnnotation {
  annotation_level: string;
  path: string;
  title: string;
  message: string;
}

const LOST_RUNNER = "The hosted runner lost communication with the server. Anything in your workflow that terminates the runner process, starves it for CPU/Memory, or blocks its network access can cause this error.";

export function runnerDisconnected(pages: JobAnnotation[][]): boolean {
  const failures = pages.flat().filter((annotation) => annotation.annotation_level === "failure");
  const [failure] = failures;
  return failures.length === 1 && failure?.path === ".github" && failure.title === "" && failure.message === LOST_RUNNER;
}
