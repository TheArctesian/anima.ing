import { describe, expect, it } from 'vitest';
import { ANSWER, sums } from '../agent-usage.fixture';
import { countOf, dayLines, lastUseWords, programTotals, repositoryLines, share, sharedHost, shortDay, tokenParts, totalTokens } from './shape';

describe('what Agent usage draws from the sums of the hub (AIS-020)', () => {
  it('each UTC day of the view has a value, a day with no use included, with the part of each program', () => {
    const { days } = dayLines(ANSWER, 'cost', null);
    expect(days.map((day) => day.day)).toEqual(['2026-11-11', '2026-11-12', '2026-11-13', '2026-11-14', '2026-11-15', '2026-11-16', '2026-11-17']);
    expect(days.map((day) => day.value)).toEqual([0, 0, 10, 0, 0, 0, 5]);
    expect(days.at(-1)?.parts).toEqual([4, 1]);
  });

  it('there is one line for each program, Claude Code first, and each keeps its colour when it is alone', () => {
    const { series } = dayLines(ANSWER, 'cost', null);
    expect(series.map((line) => [line.label, line.colour])).toEqual([['Claude Code', 1], ['Codex', 5]]);
    expect(series[1]?.points.map((point) => point.value)).toEqual([0, 0, 0, 0, 0, 0, 1]);
    const codexOnly = dayLines({ ...ANSWER, days: ANSWER.days.filter((row) => row.source === 'CODEX') }, 'cost', null);
    expect(codexOnly.series.map((line) => line.colour)).toEqual([5]);
  });

  it('AU-20: Grok has a line of its own colour, after Codex', () => {
    const grok = { ...sums({ estimatedCostUsd: null, outputTokens: 80 }), source: 'GROK', model: 'grok-4.7-build', day: '2026-11-17' } as const;
    const { series } = dayLines({ ...ANSWER, days: [grok, ...ANSWER.days] }, 'tokens', null);
    expect(series.map((line) => [line.label, line.colour])).toEqual([['Claude Code', 1], ['Codex', 5], ['Grok', 2]]);
  });

  it('the lines count what the page counts, and a picked program and model is the one line, named for it', () => {
    expect(dayLines(ANSWER, 'sessions', null).days.at(-1)?.value).toBe(7);
    expect(dayLines(ANSWER, 'tokens', null).days.at(-1)?.value).toBe(1500);
    const codex = dayLines(ANSWER, 'cost', { source: 'CODEX', model: 'gpt-5-codex' }, 'Codex gpt-5-codex');
    expect(codex.series.map((line) => line.label)).toEqual(['Codex gpt-5-codex']);
    expect(codex.days.map((day) => day.value)).toEqual([0, 0, 0, 0, 0, 0, 1]);
  });

  it('a view with no use has no line, and days that are not days give no day', () => {
    expect(dayLines({ ...ANSWER, days: [] }, 'cost', null).series).toEqual([]);
    expect(dayLines({ firstDay: 'x', lastDay: 'y', days: [] }, 'cost', null).days).toEqual([]);
    expect(dayLines({ firstDay: '2026-11-17', lastDay: '2026-11-11', days: [] }, 'cost', null).days).toEqual([]);
  });

  it('the repositories stand newest use first, and the use with no repository is last', () => {
    expect(repositoryLines(ANSWER).map((line) => [line.repository, line.lastDay])).toEqual([
      ['github.com/acme/anima', '2026-11-17'],
      ['github.com/acme/blog', '2026-11-14'],
      [null, '2026-11-17'],
    ]);
  });

  it('with the same newest day, or none known, the larger estimate is first', () => {
    const lines = repositoryLines({
      repositories: [
        { ...sums({ estimatedCostUsd: 1 }), repository: 'a' },
        { ...sums({ estimatedCostUsd: 5 }), repository: 'b' },
        { ...sums({ estimatedCostUsd: 3 }), repository: 'c' },
      ],
      newest: [{ repository: 'a', day: '2026-11-17' }],
    });
    expect(lines.map((line) => line.repository)).toEqual(['a', 'b', 'c']);
  });

});

describe('the words and the shares of Agent usage', () => {
  it('the last use is said in words from two UTC days', () => {
    expect(lastUseWords('2026-11-17', '2026-11-17')).toBe('last use today');
    expect(lastUseWords('2026-11-16', '2026-11-17')).toBe('last use yesterday');
    expect(lastUseWords('2026-11-14', '2026-11-17')).toBe('last use 3 days ago');
    expect(lastUseWords(null, '2026-11-17')).toBe('');
    expect(lastUseWords('2026-11-18', '2026-11-17')).toBe('');
  });

  it('a count, a share and the four kinds of tokens come from the sums; a group with no price counts no cost', () => {
    const group = sums({ sessions: 3, inputTokens: 1, outputTokens: 2, cacheReadTokens: 3, cacheWriteTokens: 4, estimatedCostUsd: null });
    expect(totalTokens(group)).toBe(10);
    expect([countOf(group, 'cost'), countOf(group, 'tokens'), countOf(group, 'sessions')]).toEqual([0, 10, 3]);
    expect(tokenParts(group).map((part) => [part.label, part.tokens])).toEqual([['Input', 1], ['Output', 2], ['Cache read', 3], ['Cache write', 4]]);
    expect([share(1, 4), share(5, 4), share(1, 0), share(-1, 4)]).toEqual([0.25, 1, 0, 0]);
  });

  it('the host that each repository shares is left out of the list; with two hosts, or a name with no host, none is', () => {
    const named = (...names: (string | null)[]) => names.map((repository) => ({ repository }));
    expect(sharedHost(named('github.com/acme/anima', null, 'github.com/acme/blog'))).toBe('github.com/');
    expect(sharedHost(named('github.com/acme/anima', 'gitlab.com/acme/blog'))).toBe('');
    expect(sharedHost(named('scratch', 'github.com/acme/blog'))).toBe('');
    expect(sharedHost(named(null))).toBe('');
  });

  it('a day at an end of the chart is short', () => {
    expect(shortDay('2026-11-01')).toBe('1 Nov');
    expect(shortDay('not a day')).toBe('not a day');
  });
});

describe('AIS-021: program estimates', () => {
  const local = { ...sums({ estimatedCostUsd: null, sessions: 2 }), source: 'CODEX' } as const;
  const priced = { ...local, estimatedCostUsd: 4 };
  it('leaves a gap on an unpriced day, retaining real zeroes on inactive days', () => {
    const day = { ...local, model: 'local', day: ANSWER.lastDay };
    const lines = dayLines({ ...ANSWER, days: [day] }, 'cost', null);
    expect(lines.days.at(-2)?.value).toBe(0);
    expect(lines.days.at(-1)?.value).toBeNull();
    expect(lines.series[0]?.points.at(-1)?.value).toBeNull();
    const mixed = dayLines({ ...ANSWER, days: [day, ...ANSWER.days] }, 'cost', null);
    expect(mixed.days.at(-1)?.value).toBe(5);
  });
  it('keeps an unknown price distinct from a known zero and still counts sessions', () => {
    expect(programTotals([local], 'cost')).toEqual([{ source: 'CODEX', value: null, share: null }]);
    expect(programTotals([{ ...local, estimatedCostUsd: 0 }], 'cost')[0]?.value).toBe(0);
    expect(programTotals([local], 'sessions')).toEqual([{ source: 'CODEX', value: 2, share: 1 }]);
  });
  it('adds priced models in either order without assigning an unpriced program a share', () => {
    const other = { ...local, source: 'GROK' } as const;
    for (const rows of [[other, local, priced], [priced, local, other]]) {
      expect(programTotals(rows, 'cost')).toEqual([
        { source: 'CODEX', value: 4, share: 1 },
        { source: 'GROK', value: null, share: null },
      ]);
    }
  });
});
