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
  ['endpoint_unsupported', 'This runtime cannot answer chat requests.'],
]);
