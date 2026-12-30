export const STEPS = new Map([
  ['report', 'Checking available memory and the local runtime…'],
  ['load', 'Preparing the model. The first start can take several minutes.'],
  ['validate', 'Checking the model with a test request…'],
  ['llama.cpp', 'Waiting for the first token from llama.cpp…'],
  ['magnitude', 'Waiting for the first token from Magnitude…'],
  ['rustingstrata', 'Waiting for the first token from RustingStrata…'],
]);

export const REFUSALS = new Map([
  ['does_not_fit', 'This model exceeds the memory budget. Try a smaller variant.'],
  ['memory_busy', 'Memory is in use. Wait for another request to finish.'],
  ['load_failed', 'The model could not load. Check the runtime in Hosting → Models.'],
  ['policy_stops', 'The machine’s compute policy prevents this request.'],
  ['wait_timeout', 'The model did not become ready within 15 minutes.'],
  ['queue_full', 'The local queue is full. Try again in a few seconds.'],
  ['no_validated_copy', 'This machine has no usable copy. Check Hosting → Models.'],
  ['hub_unreachable', 'Check the connection to the Hub and try again.'],
  ['account_signed_out', 'Claude Code is missing or signed out on this computer. Run claude in a terminal and sign in, then refresh models.'],
  ['account_limit', 'Your Claude plan has reached its limit. Wait for it to reset, or choose a different model.'],
  ['account_not_plain', 'Claude Code did not start with its tools off and your plan in use, so Chat stopped it.'],
  ['account_failed', 'Claude could not answer. Try again, or choose a different model.'],
  ['chatgpt_signed_out', 'Codex is missing or signed out on this computer. Run codex login in a terminal, then refresh models.'],
  ['chatgpt_limit', 'Your ChatGPT plan has reached its limit. Wait for it to reset, or choose a different model.'],
  ['chatgpt_not_plain', 'Codex did not run with its tools off and your ChatGPT plan in use, so Chat stopped it.'],
  ['chatgpt_failed', 'ChatGPT could not answer. Try again, or choose a different model.'],
  ['endpoint_unsupported', 'This runtime cannot answer chat requests.'],
]);

export function messageAfterFailure(refusal: string | undefined): string {
  return `${refusal ?? 'The model could not finish the reply.'} Your message is still in the draft.`;
}
