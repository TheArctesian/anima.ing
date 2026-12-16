// C3-RUNNERS, FIT-005, RTC-007. Exercise a private runner with synthetic requests only.
import { generate, type Endpoint } from "./probe/request.ts";

export type { Endpoint };

export async function probe(endpoint: Endpoint, prompt: string, limit: number, signal: AbortSignal) {
  try {
    const { stream, totalMs } = await generate(endpoint, { prompt, limit, mode: "probe" }, signal);
    return stream.sample(limit, totalMs);
  } catch {
    // Response bodies, headers and abort reasons can contain private text.
    throw new Error(signal.aborted ? "Local runner probe interrupted" : "Local runner probe failed");
  }
}

async function answer(endpoint: Endpoint, signal: AbortSignal, sum: string, expected: string) {
  const prompt = "What is " + sum + "? Answer with the number only.";
  const { stream } = await generate(endpoint, { prompt, limit: 32, mode: "answer" }, signal);
  return stream.answer().text.trim() === expected;
}

async function tools(endpoint: Endpoint, signal: AbortSignal) {
  const prompt = "Call record_number exactly once with the integer 7. Do not reply in words.";
  const { stream } = await generate(endpoint, { prompt, limit: 128, mode: "tool" }, signal);
  return stream.called();
}

// Evidence of a client-side interruption and a responsive follow-up. This
// alone cannot prove that the runner stopped its underlying GPU work.
async function cancel(endpoint: Endpoint, signal: AbortSignal) {
  const prompt = "List consecutive integers starting at 100 and continuing to 900, one per line.";
  const { stream } = await generate(endpoint, { prompt, limit: 256, mode: "cancel" }, signal);
  return stream.interruptible() && await answer(endpoint, signal, "6 + 3", "9");
}

async function check(signal: AbortSignal, run: () => Promise<boolean>) {
  if (signal.aborted) throw new Error("Local runner qualification interrupted");
  try {
    return await run();
  } catch {
    if (signal.aborted) throw new Error("Local runner qualification interrupted");
    return false;
  }
}

export async function qualify(endpoint: Endpoint, signal: AbortSignal) {
  const exact = (sum: string, expected: string) => check(signal, () => answer(endpoint, signal, sum, expected));
  const first = await exact("2 + 3", "5");
  const second = await exact("13 - 4", "9");
  const called = await check(signal, () => tools(endpoint, signal));
  const interrupted = await check(signal, () => cancel(endpoint, signal));
  // Wait for both to settle, even when one request was refused.
  const [a, b] = await Promise.all([exact("7 + 4", "11"), exact("3 + 5", "8")]);
  return { correct: first && second, tools: called, cancel: interrupted, parallel: a && b };
}
