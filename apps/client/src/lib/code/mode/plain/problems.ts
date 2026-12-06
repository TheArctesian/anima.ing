const WORDS = new Map<string, string>([
  ['model_address_setup', 'Connect this device’s model address and allow Anima to access its credential, then refresh models.'],
  ['hub_unreachable', 'The selected hub did not answer. Check the connection and try again.'],
  ['model_unknown', 'The selected model is no longer in the library. Refresh models and choose again.'],
  ['no_validated_copy', 'The selected model has no validated copy on this device. Load and validate a copy, then try again.'],
  ['load_failed', 'The selected model is no longer loaded. Load it on this device and try again.'],
  ['node_off', 'The model device is offline or has not reported recently. Check its connection and try again.'],
  ['policy_stops', 'The device’s compute policy is blocking model work. Check the policy before trying again.'],
  ['node_unreachable', 'The model server could not be reached safely. Check that it is running on this device.'],
  ['queue_full', 'The model is busy. Try again when the queue has room.'],
  ['runtime_unavailable', 'The local model daemon is unavailable. Check that it is running and try again.'],
  ['runtime_refused', 'The selected model refused this request. Your message is still in the draft.'],
  ['reply_interrupted', 'The model reply ended early. Your message is still in the draft.'],
]);

export function problemWords(reason: unknown, fallback: string): string {
  return typeof reason === 'string' ? WORDS.get(reason) ?? fallback : fallback;
}
