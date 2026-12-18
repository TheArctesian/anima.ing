// Use the hub placement defaults for llama.cpp CPU and CUDA/Vulkan overhead.
// Discovery lacks the KV shape. Assume an FP16 cache with 32 layers, 8 KV
// heads and 128 elements per head, and show the resulting rate in the picker.
const MIB = 2 ** 20;
const CACHE_PER_TOKEN = 128 * 1024;
const CPU_OVERHEAD = 256 * MIB;
const RESERVE = 2 * 1024 * MIB;
const DEFAULT_CONTEXT = 8192;

function gib(bytes: number): string {
  return (bytes / (1024 * MIB)).toFixed(1);
}

function range(low: number, high: number, extra = 0): string {
  const min = gib(low + extra);
  const max = gib(high + extra);
  return (min === max ? min : min + '–' + max) + ' GiB';
}

function count(value: unknown): value is number {
  return typeof value === 'number' && Number.isSafeInteger(value) && value >= 0;
}

export type RamFit = 'fits' | 'tight' | 'unknown';

function validContext(context: unknown): context is number {
  return count(context) && context > 0 && context <= 0xffff_ffff;
}

// Only cold loads on built-in local routes need a new allocation. Never
// count a running model twice, or treat the default context as measured.
export function ramFit(id: string, model: Record<string, unknown>, available: unknown): RamFit | undefined {
  if (!id.startsWith('@ollama/') && !id.startsWith('@lmstudio/')) return undefined;
  if (model.loaded !== false) return undefined;
  if (!count(available) || !count(model.bytes) || !model.bytes || !validContext(model.context)) return 'unknown';
  const required = model.bytes + model.context * CACHE_PER_TOKEN + CPU_OVERHEAD;
  return required <= available - RESERVE ? 'fits' : 'tight';
}

export function fitLabel(fit: RamFit, available: number | undefined): string {
  if (fit === 'unknown' || available === undefined) return 'CPU fit unknown';
  const label = fit === 'fits' ? 'Likely fits on CPU' : 'Low CPU headroom — try a smaller model or shorter context';
  return label + ' (' + gib(available) + ' GiB RAM available, reserving ' + gib(RESERVE) + ' GiB)';
}

export function memoryEstimate(sizes: readonly unknown[], context: unknown): string {
  const weights = sizes.filter(count).filter((size) => size > 0);
  if (!weights.length) return 'RAM/VRAM estimate unavailable (unknown weight size)';
  const low = Math.min(...weights);
  const high = Math.max(...weights);
  const tokens = validContext(context) ? context : DEFAULT_CONTEXT;
  const cache = tokens * CACHE_PER_TOKEN;
  const ram = range(low, high, cache + CPU_OVERHEAD);
  const vram = range(low, high, cache + 768 * MIB);
  return range(low, high) + ' weights · Estimated ' + ram + ' RAM (CPU) or ' + vram +
    ' VRAM (full GPU) at ' + tokens.toLocaleString() + ' tokens (128 KiB/token plus 256/768 MiB overhead)';
}

export function memoryUsage(item: Record<string, unknown>): string[] {
  if (!count(item.vram)) return [];
  const usage = [gib(item.vram) + ' GiB VRAM in use'];
  if (count(item.residentBytes) && item.residentBytes > 0 && item.residentBytes >= item.vram) {
    usage.unshift(gib(item.residentBytes - item.vram) + ' GiB RAM outside VRAM');
  }
  return usage;
}
