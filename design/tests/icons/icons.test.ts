import { describe, expect, test } from 'bun:test';
import { brandMark, MissingMarkError, type BrandSources } from '../../src/icons/brands.ts';
import type { IconSet } from '../../src/icons/iconify.ts';
import { MixedMonoError } from '../../src/icons/paint.ts';
import { parseSvg, UnsafeSvgError, type IconNode } from '../../src/icons/svg.ts';

const SQUARE = 'M0 0h24v24H0z';

function set(icons: Record<string, string>): IconSet {
  return { width: 24, height: 24, icons: Object.fromEntries(Object.entries(icons).map(([name, body]) => [name, { body }])) };
}

function sources(overrides: Partial<BrandSources> = {}): BrandSources {
  return {
    lobe: new Map([['claude-color', `<svg viewBox="0 0 24 24"><title>Claude</title><path d="${SQUARE}" fill="#D97757"></path></svg>`]]),
    logos: set({ 'github-icon': `<path fill="#161614" d="${SQUARE}"/>`, ubuntu: `<path fill="#dd4814" d="${SQUARE}"/><path fill="#fff" d="M1 1h2v2H1z"/>` }),
    simpleIcons: set({
      claude: `<path fill="currentColor" d="${SQUARE}"/>`,
      github: `<path fill="currentColor" d="${SQUARE}"/>`,
      ubuntu: `<path fill="currentColor" d="${SQUARE}"/>`,
      jellyfin: `<path fill="currentColor" d="${SQUARE}"/>`,
      vaultwarden: `<path fill="currentColor" d="${SQUARE}"/>`,
    }),
    brandColours: new Map([['jellyfin', '00A4DC'], ['vaultwarden', '000000'], ['claude', 'D97757'], ['github', '181717'], ['ubuntu', 'E95420']]),
    ...overrides,
  };
}

/** Each fill that the mark names, at any depth. */
function fills(nodes: readonly IconNode[]): string[] {
  return nodes.flatMap(([, attributes, children = []]) => [...(attributes.fill === undefined ? [] : [attributes.fill]), ...fills(children)]);
}

describe('the art of a brand mark (UI-014, R-NEW-brandcolour)', () => {
  test('takes the colour mark of Lobe Icons first, without its title', () => {
    const mark = brandMark('claude', sources());
    expect(mark.source).toBe('lobe');
    expect(mark.shape.parts).toEqual([['path', { d: SQUARE, fill: '#D97757' }]]);
  });

  test('takes the mark of logos when Lobe Icons has no colour mark of the brand', () => {
    const mark = brandMark('ubuntu', sources());
    expect(mark).toMatchObject({ source: 'logos', mono: false, main: '#DD4814' });
    expect(fills(mark.shape.parts)).toEqual(['#dd4814', '#fff']);
  });

  test('draws the Simple Icons shape in its brand colour when no colour mark exists', () => {
    const mark = brandMark('jellyfin', sources());
    expect(mark).toMatchObject({ source: 'simple-icons', mono: false, main: '#00A4DC' });
    expect(fills(mark.shape.parts)).toEqual(['#00A4DC']);
  });

  test('draws a mark that is only black in the text colour: it names no fill, so it inherits one', () => {
    for (const slug of ['github', 'vaultwarden']) {
      const mark = brandMark(slug, sources());
      expect(mark.mono, slug).toBe(true);
      expect(fills(mark.shape.parts), slug).toEqual([]);
    }
  });

  test('refuses a mark of black and white parts, which one text colour cannot draw', () => {
    const logos = set({ 'github-icon': `<path fill="#000" d="${SQUARE}"/><path fill="#fff" d="M1 1h2v2H1z"/>` });
    expect(() => brandMark('github', sources({ logos }))).toThrow(MixedMonoError);
  });

  test('refuses a slug that has no brand colour, so no mark falls back to the text colour unseen', () => {
    expect(() => brandMark('jellyfin', sources({ brandColours: new Map() }))).toThrow(MissingMarkError);
  });

  test('renames gradient ids to short local ones and keeps each reference pointing at its gradient', () => {
    const lobe = new Map([[
      'claude-color',
      '<svg viewBox="0 0 24 24"><defs><linearGradient id="lobe-a"><stop stop-color="#E2167E"/><stop offset="1" stop-color="#FE603C"/></linearGradient></defs><path d="M0 0h1v1z" fill="url(#lobe-a)"/></svg>',
    ]]);
    const [defs, path] = brandMark('claude', sources({ lobe })).shape.parts;
    expect(defs?.[2]?.[0]?.[1]).toEqual({ id: 'i0' });
    expect(path?.[1]).toEqual({ d: 'M0 0h1v1z', fill: 'url(#i0)' });
  });

  test('centres a mark that is not square in a square view box', () => {
    const logos = { icons: { 'github-icon': { body: '<path fill="#0f0" d="M0 0h10v20H0z"/>', width: 10, height: 20 } } };
    const shape = brandMark('github', sources({ logos })).shape;
    expect([shape.width, shape.height]).toEqual([20, 20]);
    expect(shape.parts[0]?.[1]).toEqual({ transform: 'translate(5 0)' });
  });
});

describe('the reader of icon markup (UI-014: safe static SVG)', () => {
  test.each([
    ['a script', '<script>alert(1)</script>'],
    ['a style sheet', '<style>path{fill:red}</style>'],
    ['an embedded document', '<foreignObject><div/></foreignObject>'],
    ['an image file', '<image href="logo.png"/>'],
    ['an event attribute', `<path d="${SQUARE}" onclick="alert(1)"/>`],
    ['a style attribute', `<path d="${SQUARE}" style="fill:red"/>`],
    ['a link to another file', '<use href="other.svg#mark"/>'],
    ['a paint from another file', `<path d="${SQUARE}" fill="url(other.svg#g)"/>`],
    ['text outside a title', '<g>Anima</g>'],
    ['markup that does not close', `<g><path d="${SQUARE}"/>`],
  ])('refuses %s', (_, markup) => {
    expect(() => parseSvg('test', markup)).toThrow(UnsafeSvgError);
  });

  test('keeps groups, gradients and local references, and leaves out titles and name spaces', () => {
    const markup = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><title>Mark</title><g opacity=".5"><path d="${SQUARE}" fill="url(#a)"/></g><use xlink:href="#a"/></svg>`;
    expect(parseSvg('test', markup)).toEqual([
      ['g', { opacity: '.5' }, [['path', { d: SQUARE, fill: 'url(#a)' }]]],
      ['use', { href: '#a' }],
    ]);
  });
});
