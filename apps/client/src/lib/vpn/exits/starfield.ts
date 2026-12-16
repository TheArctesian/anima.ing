// A static sky. Keep the same stars when the panel changes size or the palette changes.
function paint(canvas: HTMLCanvasElement): void {
  const context = canvas.getContext('2d');
  const width = canvas.clientWidth;
  const height = canvas.clientHeight;
  if (!context || !width || !height) return;
  const scale = Math.min(2, devicePixelRatio, 4096 / Math.max(width, height));
  canvas.width = Math.round(width * scale);
  canvas.height = Math.round(height * scale);
  context.scale(scale, scale);
  const style = getComputedStyle(canvas);
  const accent = style.getPropertyValue('--accent').trim();
  const light = style.getPropertyValue('--text').trim();
  let seed = 457;
  function random(): number {
    seed = Math.imul(seed, 1664525) + 1013904223 >>> 0;
    return seed / 4294967296;
  }
  const scatter = (): number => random() + random() + random() - 1.5;
  const glow = ([x, y]: [number, number], radius: number, color: string, strength: number): void => {
    const gradient = context.createRadialGradient(x, y, 0, x, y, radius);
    gradient.addColorStop(0, color);
    gradient.addColorStop(1, 'transparent');
    context.fillStyle = gradient;
    context.globalAlpha = strength;
    context.fillRect(x - radius, y - radius, 2 * radius, 2 * radius);
  };

  const span = Math.min(width, height);
  const band = (x: number): number => height * (1.13 - x / width + 0.045 * Math.sin(9 * x / width));
  for (let i = 0; i < 220; i++) {
    const x = random() * width;
    glow([x, band(x) + scatter() * span * 0.21], span * (0.025 + random() * 0.16), accent, 0.024);
  }
  for (let i = 0; i < Math.min(5500, width * height / 285); i++) {
    const x = random() * width;
    const y = i % 2 ? random() * height : band(x) + scatter() * span * 0.24;
    const power = random() ** 6;
    const size = 0.48 + power * 1.1;
    const tint = random() < 0.4 ? accent : light;
    if (power > 0.95) glow([x, y], 5, accent, 0.32);
    context.globalAlpha = 0.18 + power * 0.68;
    context.fillStyle = tint;
    context.fillRect(x - size / 2, y - size / 2, size, size);
  }

  // A tilted spiral near the upper edge, clear of the central map.
  context.translate(width * 0.88, height * 0.12);
  context.rotate(-0.5);
  context.scale(1, 0.42);
  const radius = Math.min(94, span * 0.13);
  glow([0, 0], radius, accent, 0.22);
  glow([0, 0], radius * 0.35, light, 0.42);
  glow([0, 0], radius * 0.11, light, 0.75);
  for (let i = 0; i < 2300; i++) {
    const t = random();
    const angle = t * 5.6 + (i % 2) * Math.PI + scatter() * 0.7;
    const r = radius * (t + scatter() * 0.1);
    context.globalAlpha = 0.38 * (1 - t);
    context.fillStyle = i % 3 ? accent : light;
    context.fillRect(Math.cos(angle) * r, Math.sin(angle) * r, 0.95, 1.6);
  }
}

export function starfield(canvas: HTMLCanvasElement): () => void {
  const draw = (): void => paint(canvas);
  const size = new ResizeObserver(draw);
  const palette = new MutationObserver(draw);
  size.observe(canvas);
  palette.observe(document.documentElement, { attributes: true, attributeFilter: ['data-theme', 'data-palette'] });
  return () => { size.disconnect(); palette.disconnect(); };
}
