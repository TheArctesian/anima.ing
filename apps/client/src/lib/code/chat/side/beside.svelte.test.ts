// @vitest-environment jsdom
import { tick } from 'svelte';
import { afterEach, describe, expect, it } from 'vitest';
import { SideChatBeside } from './beside.svelte';

afterEach(() => {
  document.body.innerHTML = '';
});

function button(label: string): HTMLButtonElement {
  const made = document.createElement('button');
  made.textContent = label;
  document.body.append(made);
  return made;
}

describe('TH80: the Side Chat beside its parent', () => {
  it('shows only while its parent is the open thread', () => {
    const beside = new SideChatBeside();
    beside.open('parent', 'child', null);
    expect(beside.shownFor('parent')).toEqual({ parent: 'parent', child: 'child' });
    expect(beside.shownFor('other')).toBeNull();
  });

  it('keeps the visual reply target for the same child and clears it for a different child', () => {
    const beside = new SideChatBeside();
    beside.open('parent', 'child', null);
    beside.useForParent = true;
    beside.open('parent', 'child', null);
    expect(beside.useForParent).toBe(true);
    beside.open('parent', 'other child', null);
    expect(beside.useForParent).toBe(false);
  });

  it('returns focus to the control that opened it, or to the details toggle when that control is gone', async () => {
    const beside = new SideChatBeside();
    const opener = button('Open');
    const page = document.createElement('div');
    page.innerHTML = '<span data-details-toggle><button>Details</button></span>';
    document.body.append(page);
    const fallback = page.querySelector('button');
    beside.open('parent', 'child', opener);
    beside.close(true, page);
    await tick();
    expect(document.activeElement).toBe(opener);
    expect(beside.opened).toBeNull();

    beside.open('parent', 'child', opener);
    opener.remove();
    beside.close(true, page);
    await tick();
    expect(document.activeElement).toBe(fallback);
  });

  it('leaves focus in place when closed without returning focus', async () => {
    const beside = new SideChatBeside();
    const opener = button('Open');
    const elsewhere = button('Elsewhere');
    beside.open('parent', 'child', opener);
    elsewhere.focus();
    beside.close();
    await tick();
    expect(document.activeElement).toBe(elsewhere);
  });
});
