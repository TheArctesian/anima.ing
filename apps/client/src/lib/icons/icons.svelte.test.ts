// @vitest-environment jsdom
import { mount, unmount } from 'svelte';
import { afterEach, describe, expect, it } from 'vitest';
import ClaudeMark from '$lib/code/icons/ClaudeMark.svelte';
import OpenAiMark from '$lib/code/icons/OpenAiMark.svelte';
import Icon from './Icon.svelte';
import { iconShape, type IconName } from './icons';
import { ICON_SHAPES } from './shapes';

const names = Object.keys(ICON_SHAPES) as IconName[];
const mounted: ReturnType<typeof mount>[] = [];

function draw(name: IconName): SVGSVGElement {
  const target = document.body.appendChild(document.createElement('div'));
  mounted.push(mount(Icon, { target, props: { name } }));
  const svg = target.querySelector('svg');
  if (svg === null) throw new Error(`${name} drew no svg`);
  return svg;
}

/** The fill each drawn shape of the mark (not its tile) gets from its own attribute or the nearest group that names one, else from the svg's CSS. */
function shapeFills(svg: Element): (string | null)[] {
  const shapes = [...svg.querySelectorAll('path, circle, rect:not(.tile), ellipse, polygon')].filter((shape) => shape.closest('defs, clipPath, mask') === null);
  return shapes.map((shape) => shape.closest('[fill]')?.getAttribute('fill') ?? null);
}

afterEach(() => {
  for (const app of mounted.splice(0)) void unmount(app);
  document.body.replaceChildren();
});

describe('icon table (UI-014, UI-016)', () => {
  it('names every icon by its Iconify id, Carbon or a Simple Icons slug, or one of our own marks', () => {
    for (const name of names) expect(name).toMatch(/^(carbon|simple-icons|anima|upstream):[a-z0-9]+(-[a-z0-9]+)*$/);
  });

  it('gives every icon a square view box and at least one shape', () => {
    for (const name of names) {
      const shape = iconShape(name);
      expect(shape.width, name).toBe(shape.height);
      expect(shape.parts.length, name).toBeGreaterThan(0);
    }
  });
});

describe('Icon', () => {
  it('UI-015: draws a Carbon icon hidden from assistive technology, in the text colour, with the icon’s shapes', () => {
    const svg = draw('carbon:chip');
    expect(svg.getAttribute('aria-hidden')).toBe('true');
    expect(svg.getAttribute('viewBox')).toBe('0 0 32 32');
    expect(svg.querySelectorAll('path')).toHaveLength(iconShape('carbon:chip').parts.length);
    expect(svg.querySelector('path')?.namespaceURI).toBe('http://www.w3.org/2000/svg');
    expect(shapeFills(svg).every((fill) => fill === null)).toBe(true);
  });

  it('UI-014: draws a colour brand mark in its own colours, not in the text colour', () => {
    const fills = shapeFills(draw('simple-icons:google'));
    expect(fills.length).toBeGreaterThan(0);
    expect(fills.every((fill) => fill !== null && /^#[0-9A-F]{6}$/i.test(fill))).toBe(true);
    expect(new Set(fills).size).toBeGreaterThan(1);
  });

  it('UI-014: draws a Simple Icons shape in its brand colour', () => {
    expect(new Set(shapeFills(draw('simple-icons:jellyfin')))).toEqual(new Set(['#00A4DC']));
  });

  it('UI-014: draws a mark that is only black in the text colour, so it shows in both appearances', () => {
    const svg = draw('simple-icons:openai');
    expect(shapeFills(svg).every((fill) => fill === null)).toBe(true);
  });

  it('UI-014: puts a dark mark on a light tile that shows only in the dark appearance', () => {
    const tile = draw('simple-icons:debian').querySelector('rect.tile');
    expect(tile?.classList.contains('tile-light')).toBe(true);
    expect((tile?.parentElement as SVGGElement | null)?.style.getPropertyValue('--tile-shown')).toBe('var(--appearance-dark)');
  });

  it('UI-014: puts a light mark on a dark tile that shows only in the light appearance', () => {
    const tile = draw('simple-icons:grafana').querySelector('rect.tile');
    expect(tile?.classList.contains('tile-dark')).toBe(true);
    expect((tile?.parentElement as SVGGElement | null)?.style.getPropertyValue('--tile-shown')).toBe('var(--appearance-light)');
  });

  it('UI-014: gives no tile to an interface icon or to a mark in the text colour', () => {
    for (const name of ['carbon:chip', 'simple-icons:openai'] as const) expect(draw(name).querySelector('rect.tile'), name).toBeNull();
  });

  it('gives each copy of a gradient mark its own gradient ids, and each copy points at its own', () => {
    const copies = [draw('simple-icons:meta'), draw('simple-icons:meta')];
    const ids = copies.map((svg) => [...svg.querySelectorAll('linearGradient')].map((gradient) => gradient.id));
    expect(ids[0]?.length).toBeGreaterThan(0);
    expect(ids[0]?.some((id) => ids[1]?.includes(id))).toBe(false);
    for (const svg of copies) {
      const references = [...svg.querySelectorAll('[fill^="url(#"]')].map((shape) => /url\(#(.+)\)/.exec(shape.getAttribute('fill') ?? '')?.[1]);
      expect(references.length).toBeGreaterThan(0);
      for (const id of references) expect(svg.querySelector(`[id="${id ?? ''}"]`)?.tagName, id).toBe('linearGradient');
    }
  });
});

describe('the marks of the programs in Code (UI-014, R-396)', () => {
  it('draws the mark of Claude in its own colour', () => {
    mounted.push(mount(ClaudeMark, { target: document.body, props: { class: 'code-icon' } }));
    const svg = document.body.querySelector('svg.code-icon');
    expect(svg).not.toBeNull();
    expect(shapeFills(svg ?? document.body).every((fill) => fill !== null && fill !== 'currentColor')).toBe(true);
  });

  it('draws the mark of OpenAI in the text colour', () => {
    mounted.push(mount(OpenAiMark, { target: document.body, props: { class: 'code-icon' } }));
    const svg = document.body.querySelector('svg.code-icon');
    expect(svg?.querySelector('path')).not.toBeNull();
    expect(shapeFills(svg ?? document.body).every((fill) => fill === 'currentColor')).toBe(true);
  });
});
