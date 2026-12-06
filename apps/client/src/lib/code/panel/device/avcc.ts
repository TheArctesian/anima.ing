const MAX_MESSAGE_BYTES = 4 * 1024 * 1024;
const MAX_CONFIGURATION_BYTES = 16 * 1024;
const HEADER_BYTES = 5;
export const MAX_DISPLAY_EDGE = 4096;

type Packet =
  | { readonly kind: 'configuration'; readonly config: VideoDecoderConfig }
  | { readonly kind: 'key' | 'delta'; readonly bytes: Uint8Array<ArrayBuffer> }
  | { readonly kind: 'seed' };

/** K4's binary envelope is length, tag, then a complete AVC access unit or config record. */
export function packetFrom(bytes: ArrayBuffer): Packet | undefined {
  if (bytes.byteLength <= HEADER_BYTES || bytes.byteLength > MAX_MESSAGE_BYTES) return;
  const wire = new DataView(bytes);
  if (wire.getUint32(0) !== bytes.byteLength - 4) return;
  const payload = new Uint8Array(bytes, HEADER_BYTES);
  switch (wire.getUint8(4)) {
    case 1: {
      const config = decoderConfig(payload);
      return config === undefined ? undefined : { kind: 'configuration', config };
    }
    case 2: return { kind: 'key', bytes: payload };
    case 3: return { kind: 'delta', bytes: payload };
    case 4: return { kind: 'seed' };
  }
}

function decoderConfig(description: Uint8Array<ArrayBuffer>): VideoDecoderConfig | undefined {
  if (description.length < 7 || description.length > MAX_CONFIGURATION_BYTES || description[0] !== 1) return;
  const length = description[4];
  if (length === undefined || (length & 3) !== 3) return;
  // WebCodecs takes the AVCDecoderConfigurationRecord as description for length-prefixed AVC.
  const suffix = Array.from(description.subarray(1, 4), (byte) => byte.toString(16).padStart(2, '0')).join('');
  return { codec: `avc1.${suffix}`, description, optimizeForLatency: true };
}

function record(value: unknown): Record<string, unknown> | undefined {
  return typeof value === 'object' && value !== null && !Array.isArray(value)
    ? value as Record<string, unknown>
    : undefined;
}

function boundedInteger(value: unknown, max: number): value is number {
  return typeof value === 'number' && Number.isSafeInteger(value) && value > 0 && value <= max;
}

export function frameNumber(text: string, generation: number, previous: number): number | undefined {
  if (text.length > 2048) return;
  const decoded: unknown = JSON.parse(text);
  const value = record(decoded);
  const reference = record(value?.reference);
  const display = record(value?.display);
  if (!reference || !display || reference.generation !== generation) return;
  if (!boundedInteger(display.width, MAX_DISPLAY_EDGE) || !boundedInteger(display.height, MAX_DISPLAY_EDGE)) return;
  const number = reference.number;
  return boundedInteger(number, Number.MAX_SAFE_INTEGER) && number > previous ? number : undefined;
}
