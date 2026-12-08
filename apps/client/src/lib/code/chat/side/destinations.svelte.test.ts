// @vitest-environment jsdom
import { tick } from 'svelte';
import { describe, expect, it, vi } from 'vitest';
import type { DraftContext } from '../../composer/context/context';
import { contextDestinations } from './context-destination';
import { focusOpener } from '../page-keys';
import { SideChatShown } from './shown.svelte';

const fileLines = (sourceThread: string) => ({ kind: 'file-lines', sourceThread }) as unknown as DraftContext;
const quotedTurn = (sourceThread: string) => ({ kind: 'quoted-turn', sourceThread }) as unknown as DraftContext;

describe('context destinations', () => {
  function routes(lineage: string | null, sideChild: string | null) {
    const here = { addContext: vi.fn(() => true) };
    const beside = { addWorkspaceContext: vi.fn(() => true) };
    return { here, beside, contexts: contextDestinations(() => ({ lineage, sideChild, here, beside })) };
  }

  it('adds a workspace context only to the composer of the open thread it came from', () => {
    const { here, contexts } = routes('parent', null);
    expect(contexts.workspace('parent', fileLines('parent'))).toBe(true);
    expect(contexts.workspace('other', fileLines('other'))).toBe(false);
    expect(contexts.workspace('parent', fileLines('other'))).toBe(false);
    expect(here.addContext).toHaveBeenCalledTimes(1);
  });

  it('adds a quoted turn of the open Side Chat to its parent, and nothing else from the side', () => {
    const { here, contexts } = routes('parent', 'child');
    expect(contexts.sideReply('parent', quotedTurn('child'))).toBe(true);
    expect(contexts.sideReply('parent', fileLines('child'))).toBe(false);
    expect(contexts.sideReply('parent', quotedTurn('stranger'))).toBe(false);
    expect(routes('parent', null).contexts.sideReply('parent', quotedTurn('child'))).toBe(false);
    expect(here.addContext).toHaveBeenCalledTimes(1);
  });

  it('adds a workspace context to the open Side Chat only while that Side Chat is open', () => {
    const { beside, contexts } = routes('parent', 'child');
    expect(contexts.sideWorkspace('child', 'parent', fileLines('parent'))).toBe(true);
    expect(contexts.sideWorkspace('closed', 'parent', fileLines('parent'))).toBe(false);
    expect(routes('other', 'child').contexts.sideWorkspace('child', 'parent', fileLines('parent'))).toBe(false);
    expect(beside.addWorkspaceContext).toHaveBeenCalledTimes(1);
  });
});

describe('the Side Chat beside a thread', () => {
  it('shows only beside its parent and keeps the visual target for the same child', () => {
    const side = new SideChatShown();
    side.open('parent', 'child', null);
    side.visualTarget = true;
    expect(side.of('parent')).toEqual({ parent: 'parent', child: 'child' });
    expect(side.of('other')).toBeNull();
    side.open('parent', 'child', null);
    expect(side.visualTarget).toBe(true);
    side.open('parent', 'second', null);
    expect(side.visualTarget).toBe(false);
  });

  it('returns focus to where it opened from, or to the details toggle when that element is gone', async () => {
    const side = new SideChatShown();
    const from = document.body.appendChild(document.createElement('button'));
    const page = document.body.appendChild(document.createElement('div'));
    page.innerHTML = '<span data-details-toggle><button>Details</button></span>';
    const fallback = page.querySelector('button');
    const back = (opener: HTMLElement | null): void => { focusOpener(opener, page); };
    side.open('parent', 'child', from);
    side.close(back);
    await tick();
    expect(document.activeElement).toBe(from);
    expect(side.of('parent')).toBeNull();

    side.open('parent', 'child', from);
    from.remove();
    side.close(back);
    await tick();
    expect(document.activeElement).toBe(fallback);
  });

  it('leaves focus alone when closed without a fallback', async () => {
    const side = new SideChatShown();
    const from = document.body.appendChild(document.createElement('button'));
    const elsewhere = document.body.appendChild(document.createElement('input'));
    elsewhere.focus();
    side.open('parent', 'child', from);
    side.close();
    await tick();
    expect(document.activeElement).toBe(elsewhere);
  });
});
