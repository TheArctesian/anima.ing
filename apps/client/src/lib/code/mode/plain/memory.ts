// Use the hub placement defaults for llama.cpp CPU and CUDA/Vulkan overhead.
// Discovery lacks the KV shape. Assume an FP16 cache with 32 layers, 8 KV
// heads and 128 elements per head, and show the resulting rate in the picker.
const MIB = 2 ** 20;
const CACHE_PER_TOKEN = 128 * 1024;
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

export function memoryEstimate(sizes: readonly unknown[], context: unknown): string {
  const weights = sizes.filter(count).filter((size) => size > 0);
  if (!weights.length) return 'RAM/VRAM estimate unavailable (unknown weight size)';
  const low = Math.min(...weights);
  const high = Math.max(...weights);
  const tokens = count(context) && context > 0 && context <= 0xffff_ffff ? context : DEFAULT_CONTEXT;
  const cache = tokens * CACHE_PER_TOKEN;
  const ram = range(low, high, cache + 256 * MIB);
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
