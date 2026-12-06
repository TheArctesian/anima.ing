import { expect, test, type Page } from '@playwright/test';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../gallery/threads/scenario';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';

const FOLDER = '/Users/you/anima';
interface Calls { query: unknown[]; started: unknown[] }
type ReplyMode = 'hold' | 'reject' | 'list';

async function installCommandFixture(page: Page): Promise<void> {
  await page.evaluate((folder) => {
    const shell = Reflect.get(window, '__TAURI_INTERNALS__') as {
      invoke: (command: string, args?: Record<string, unknown>) => Promise<unknown>;
    };
    const call = shell.invoke;
    const fixture: Calls & { mode: ReplyMode; release?: () => void } = { query: [], started: [], mode: 'hold' };
    Reflect.set(window, '__draftCommands', fixture);
    shell.invoke = async (command, args) => {
      if (command !== 'agent_runner_call') return call(command, args);
      const action = (args?.['action'] ?? {}) as Record<string, unknown>;
      if (action['call'] === 'start') fixture.started.push(action);
      if (action['call'] !== 'commands') return call(command, args);
      fixture.query.push(action);
      if (action['program'] !== 'claude_code' || action['folder'] !== folder || fixture.mode === 'reject') {
        return { outcome: 'refused', refusal: 'program_not_found' };
      }
      if (fixture.mode === 'hold') await new Promise<void>((done) => { fixture.release = done; });
      return { outcome: 'commands', pending: false, skills: [], commands: [
        { name: 'review:local', description: 'Review the selected project', run: 'text' },
        { name: 'review:export', run: 'text', leaves_computer: true },
        { name: 'review:unavailable', run: 'call' },
      ] };
    };
  }, FOLDER);
}

async function replies(page: Page, mode: ReplyMode): Promise<void> {
  await page.evaluate((next) => {
    const state = Reflect.get(window, '__draftCommands') as { mode: ReplyMode; release?: () => void };
    state.mode = next;
    state.release?.();
  }, mode);
}

function requests(page: Page): Promise<Calls> {
  return page.evaluate(() => {
    const { query, started } = Reflect.get(window, '__draftCommands') as Calls;
    return { query, started };
  });
}

for (const width of [720, 1440]) {
  test(`draft Claude commands stay with an eligible selected project at ${width}px`, async ({ context, page }) => {
    await page.setViewportSize({ width: 1440, height: 800 });
    await installDesktopShell(context, EVERY_STATE);
    await (await installSyntheticHub(context)).signIn();
    await page.goto(`${HUB_ORIGIN}/code`);
    const inbox = page.getByRole('complementary', { name: 'Threads of this computer' });
    await inbox.getByRole('button', { name: /Why does the gates run stop at limits/ }).click();
    await inbox.getByRole('button', { name: 'New thread' }).click();
    await installCommandFixture(page);
    await page.setViewportSize({ width, height: 800 });

    const draft = page.getByRole('textbox', { name: /Message New thread/ });
    const menu = page.getByRole('listbox', { name: 'Commands' });
    const local = menu.getByRole('option', { name: /review:local/ });
    expect(await requests(page)).toEqual({ query: [], started: [] });
    await draft.pressSequentially('/review');
    await expect.poll(() => requests(page).then(({ query }) => query)).toEqual([
      { call: 'commands', program: 'claude_code', folder: FOLDER },
    ]);
    await page.getByRole('button', { name: 'or start without a project' }).press('Enter');
    await replies(page, 'list');
    await expect(local).toHaveCount(0);
    await draft.fill('');
    await draft.pressSequentially('/review');
    await expect(local).toHaveCount(0);
    expect((await requests(page)).query).toHaveLength(1);

    await page.getByRole('button', { name: 'No project' }).press('Enter');
    await page.getByRole('listbox', { name: 'Projects' }).getByRole('option', { name: /anima/i }).first().click();
    await draft.fill('');
    await draft.pressSequentially('/review');
    await expect(local).toBeVisible();
    await expect(menu).not.toContainText(/review:export|review:unavailable/);
    await draft.press('Enter');
    await expect(draft).toContainText('/review:local');
    expect((await requests(page)).started).toEqual([]);

    await page.getByRole('button', { name: 'or start without a project' }).press('Enter');
    await draft.press('Enter');
    await expect(page.getByText(/This Claude command is unavailable in the selected project/)).toBeVisible();
    await expect(draft).toContainText('/review:local');
    expect((await requests(page)).started).toEqual([]);
    await page.getByRole('button', { name: 'No project' }).press('Enter');
    await page.getByRole('listbox', { name: 'Projects' }).getByRole('option', { name: /anima/i }).first().click();

    await replies(page, 'reject');
    await draft.press('Enter');
    await expect(page.getByText(/This Claude command is unavailable in the selected project/)).toBeVisible();
    await expect(draft).toContainText('/review:local');
    expect((await requests(page)).started).toEqual([]);

    await replies(page, 'list');
    await draft.press('Enter');
    await expect.poll(() => requests(page).then(({ started }) => started)).toEqual([
      expect.objectContaining({ call: 'start', program: 'claude_code', folder: FOLDER, prompt: '/review:local ' }),
    ]);
  });
}
