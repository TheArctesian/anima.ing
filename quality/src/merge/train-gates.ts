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
  // A job that GitHub never gave a runner ends as cancelled, and only the aggregate fails.
  const unsuccessful = ended.filter((job) => job.name !== "passed" && job.conclusion !== "success" && job.conclusion !== "skipped");
  const job = failed.find((one) => one.name !== "passed") ?? unsuccessful[0] ?? failed[0];
  if (job === undefined) return undefined;

  // GitHub reruns dependent jobs too. A failed base would repeat the whole train. A runner lost
  // inside a step also fails that step, so the annotations of the job, not its steps, decide the retry.
  const otherFailure = unsuccessful.some((one) => one !== job);
  return job.name === "base" || job.name === "passed" || otherFailure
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
const NO_RUNNER = "The job was not acquired by Runner of type hosted even after multiple attempts";
// The job limit in gates.yml stops a runner that hangs long before GitHub notices that it is lost.
const CANCELLED = "The operation was canceled.";
// GitHub words the limit both ways; the second form was seen on 2026-12-09.
const TIMED_OUT = /^(The job running on runner .+ has exceeded the maximum execution time of \d+ minutes\.|The job has exceeded the maximum execution time of \d+m\d+s)$/;

function runnerFault(message: string): boolean {
  return message === LOST_RUNNER || message === NO_RUNNER || TIMED_OUT.test(message);
}

/** True when the one failure of a job is GitHub's: its runner was lost, never acquired, or hung to the job limit. */
export function runnerDisconnected(pages: JobAnnotation[][]): boolean {
  // A job stopped at its time limit also gets this second annotation; alone, it is a cancel by a person.
  const failures = pages.flat().filter((annotation) => annotation.annotation_level === "failure" && annotation.message !== CANCELLED);
  const [failure] = failures;
  return failures.length === 1 && failure?.path === ".github" && failure.title === "" && runnerFault(failure.message);
}
