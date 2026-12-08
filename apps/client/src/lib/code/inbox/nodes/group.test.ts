import { describe, expect, it } from 'vitest';
import type { InboxParts, InboxRow } from '../inbox';
import { byNode, sectionRows } from './group';
import type { ListedNode } from './tag';

const node = (id: string, name: string, more: Partial<ListedNode> = {}): ListedNode => ({ id, name, os: 'LINUX', distribution: null, status: 'UP', here: false, ...more });
const HERE = node('here', 'framework', { here: true });

function item(id: string, on: ListedNode): InboxRow {
  return { row: { id, program: 'codex', title: id, folder: null, branch: null, model: null, started: null, last: null, tail: 'turn_ended', pinned: false, archived: false }, state: 'idle', status: null, project: '', recedes: true, since: null, wakes: null, node: { id: on.id, name: on.name, here: on.here } };
}

const EMPTY: InboxParts = { pinned: [], active: [], working: [], snoozed: [], settled: [] };

describe('TH183: the inbox grouped by node', () => {
  it('puts this computer first, then the other nodes by name', () => {
    const zeta = node('z', 'zeta');
    const alpha = node('a', 'alpha');
    const parts = { ...EMPTY, active: [item('1', zeta), item('2', alpha), item('3', HERE)] };
    expect(byNode(parts, [zeta, alpha, HERE]).map((section) => section.node.name)).toEqual(['framework', 'alpha', 'zeta']);
  });

  it('keeps a node that is down visible with no thread, and hides an up node with none', () => {
    const down = node('d', 'bazzite', { status: 'DOWN' });
    const quiet = node('q', 'quiet');
    const names = byNode(EMPTY, [quiet, down, HERE]).map((section) => section.node.name);
    expect(names).toEqual(['framework', 'bazzite']);
  });

  it('takes pinned, active and working threads into the sections, and leaves Settled and Snoozed to the shelves', () => {
    const other = node('o', 'other');
    const parts = { pinned: [item('p', other)], active: [item('a', other)], working: [item('w', other)], snoozed: [item('s', other)], settled: [item('x', other)] };
    const [section] = byNode(parts, [other]);
    expect(section?.rows.map((row) => row.row.id)).toEqual(['p', 'a', 'w']);
  });

  it('shows a thread whose node the hub does not list, under the name its row carries', () => {
    const ghost = node('g', 'ghost');
    const sections = byNode({ ...EMPTY, active: [item('1', ghost)] }, [HERE]);
    expect(sections.map((section) => section.node.name)).toEqual(['framework', 'ghost']);
    expect(sections[1]?.node.status).toBeNull();
  });

  it('lists the rows of the sections in the order of the list, for the keys', () => {
    const other = node('o', 'other');
    const sections = byNode({ ...EMPTY, active: [item('1', other), item('2', HERE)] }, [other, HERE]);
    expect(sectionRows(sections).map((row) => row.row.id)).toEqual(['2', '1']);
  });
});
