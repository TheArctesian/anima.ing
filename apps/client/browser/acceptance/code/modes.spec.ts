import { expect, test, type Locator, type Page } from '@playwright/test';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../gallery/threads/scenario';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';

// Local model IPC is available on the Linux and macOS desktop shells.
test.use({ userAgent: "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 Chrome/145.0.0.0 Safari/537.36" });

test('Settings shows the desktop Code shortcut reference', async ({ context, page }) => {
  await installDesktopShell(context, EVERY_STATE);
  const hub = await installSyntheticHub(context);
  await hub.signIn();
  await page.goto(`${HUB_ORIGIN}/settings#settings-code-shortcuts`);
  const keys = page.getByRole('region', { name: 'Code shortcuts' });
  await expect(keys.getByRole('row', { name: /Switch between Code and Chat.*On desktop/ })).toBeVisible();
  await expect(keys.getByRole('row', { name: /Split the terminal/ })).toHaveCount(0);
});

test('the desktop Code switch is always available and keeps each window in its own mode', async ({ context, page }) => {
  const fixture = { model: 'local-model', prompt: 'Reply from local Chat', reply: 'root = Card("Computer", [["Memory","16 GB"]])' };
  await installDesktopShell(context, { ...EVERY_STATE, plainChat: fixture });
  const hub = await installSyntheticHub(context, {});
  await hub.signIn();
  const code = page.getByRole('button', { name: 'Code mode', exact: true });
  const chat = page.getByRole('button', { name: 'Chat mode', exact: true });
  const inbox = page.getByRole('complementary', { name: 'Threads of this computer' });
  const shortcut = await page.evaluate(() => /Macintosh|Mac OS X/.test(navigator.userAgent) ? 'Meta+Shift+Period' : 'Control+Shift+Period');

  await page.goto(`${HUB_ORIGIN}/code`);
  await expect(inbox).toBeVisible();
  await expect(code).toHaveAttribute('aria-pressed', 'true');
  const group = page.getByRole('group', { name: 'Code and Chat modes' });
  await expect(group.getByRole('button').first()).toHaveAccessibleName('Chat mode');
  await inbox.getByRole('button', { name: 'New thread' }).click();
  const draft = page.getByRole('textbox', { name: /message|prompt/i });
  await draft.fill('Keep this Code draft');

  await page.keyboard.press(shortcut);
  await expect(chat).toHaveAttribute('aria-pressed', 'true');
  await expect(chat).toBeFocused();
  const composer = page.getByRole('form', { name: 'Chat composer' });
  await expect(composer.getByRole('button', { name: 'Model, ' + fixture.model, exact: true })).toBeVisible();
  await composer.getByRole('textbox', { name: 'Message' }).fill(fixture.prompt);
  await composer.getByRole('button', { name: 'Send', exact: true }).click();
  await expect(page.getByText('16 GB', { exact: true })).toBeVisible();
  await expect(inbox).toHaveCount(0);
  await page.keyboard.press(shortcut.startsWith('Meta') ? 'Meta+k' : 'Control+k');
  const palette = page.getByRole('dialog', { name: 'Command palette' });
  await palette.getByRole('option', { name: /Switch between Code and Chat/ }).click();
  await expect(draft).toHaveText('Keep this Code draft');
  await chat.click();
  await expect(page.getByText('16 GB', { exact: true })).toBeVisible();

  const other = await context.newPage();
  await other.goto(`${HUB_ORIGIN}/code`);
  await expect(other.getByRole('button', { name: 'Code mode', exact: true })).toHaveAttribute('aria-pressed', 'true');
  await page.goto(`${HUB_ORIGIN}/settings#settings-code-appearance`);
  await expect(page.getByRole('radiogroup', { name: 'Chat mode' })).toHaveCount(0);
  await page.getByRole('navigation', { name: 'Main' }).getByRole('link', { name: /^Code(?:\s|$)/ }).click();
  await expect(page).toHaveURL(`${HUB_ORIGIN}/code`);
  await expect(chat).toHaveAttribute('aria-pressed', 'true');
  await page.setViewportSize({ width: 660, height: 700 });
  await code.click();
  await expect(code).toHaveAttribute('aria-pressed', 'true');
  await chat.focus();
  await page.keyboard.press('Enter');
  await expect(chat).toHaveAttribute('aria-pressed', 'true');
  const compactSend = composer.getByRole('button', { name: 'Send', exact: true });
  await expect(compactSend).toBeInViewport({ ratio: 1 });
  expect(await centerCanBePressed(compactSend)).toBe(true);
  await other.close();
});

function centerCanBePressed(locator: Locator): Promise<boolean> {
  return locator.evaluate((button) => {
    const { x, y, width, height } = button.getBoundingClientRect();
    return button.contains(document.elementFromPoint(x + width / 2, y + height / 2));
  });
}

async function clearChat(page: Page): Promise<void> {
  await page.getByRole('button', { name: 'Chat options' }).click();
  await page.getByRole('menuitem', { name: 'Clear chat…' }).click();
}

async function openChat(page: Page): Promise<void> {
  await page.goto(`${HUB_ORIGIN}/code`);
  await page.getByRole('button', { name: 'Chat mode', exact: true }).click();
}

test('restores completed turns and an unsent draft, sends their exact history and clears on confirmation', async ({ context, page }) => {
  const answered = 'The local model answered.';
  const fixture = {
    model: 'local-model',
    prompt: 'Reply from local Chat',
    reply: `${answered}\n\n| Scope | State |\n| --- | --- |\n| Local | Ready |`,
    followup: { prompt: 'Keep this unsent until reload', reply: 'The model received the full saved conversation.' },
  };
  await installDesktopShell(context, { ...EVERY_STATE, plainChat: fixture });
  await (await installSyntheticHub(context)).signIn();
  await openChat(page);
  const composer = page.getByRole('form', { name: 'Chat composer' });
  const shortcut = await page.evaluate(() => /Macintosh|Mac OS X/.test(navigator.userAgent) ? 'Meta' : 'Control');
  await expect(composer.getByRole('button', { name: 'Model, ' + fixture.model, exact: true })).toBeVisible();
  await composer.getByRole('textbox', { name: 'Message' }).fill(fixture.prompt);
  await composer.getByRole('button', { name: 'Send', exact: true }).click();
  await expect(page.getByRole('table').getByRole('cell', { name: 'Ready' })).toBeVisible();
  const message = composer.getByRole('textbox', { name: 'Message' });
  await message.fill(fixture.followup.prompt);
  await page.reload();
  await expect(message).toHaveText(fixture.followup.prompt);
  await expect(page.getByText(answered)).toBeVisible();
  await expect(composer.getByRole('button', { name: 'Send', exact: true })).toHaveAttribute('aria-disabled', 'false');
  const submit = shortcut + '+Enter';
  await message.press(submit);
  await expect(page.getByText(fixture.followup.reply)).toBeVisible();
  await page.reload();
  await expect(page.getByText(fixture.followup.reply)).toBeVisible();
  await expect(message).toHaveText('');

  await clearChat(page);
  const clearing = page.getByRole('dialog', { name: 'Clear this chat?' });
  await clearing.getByRole('button', { name: 'Cancel' }).click();
  await expect(page.getByText(fixture.followup.reply)).toBeVisible();
  await clearChat(page);
  await clearing.getByRole('button', { name: 'Clear chat' }).click();
  await expect(message).toBeFocused();
  await page.reload();
  await expect(page.getByText(fixture.followup.reply)).toHaveCount(0);
  await expect(page.getByText('What can I help with?')).toBeVisible();

});

test('restores more than 24 exchanges, continues the conversation and keeps a different account empty', async ({ context, page }) => {
  const fixture = { model: 'local-model', prompt: 'Keep every turn', reply: 'Saved local reply.' };
  await installDesktopShell(context, { ...EVERY_STATE, plainChat: fixture });
  await (await installSyntheticHub(context)).signIn();
  await openChat(page);
  const composer = page.getByRole('form', { name: 'Chat composer' });
  const message = composer.getByRole('textbox', { name: 'Message' });
  const send = composer.getByRole('button', { name: 'Send', exact: true });
  await expect(composer.getByRole('button', { name: 'Model, ' + fixture.model, exact: true })).toBeVisible();
  const replies = page.getByRole('article', { name: 'Reply from ' + fixture.model }).getByText(fixture.reply, { exact: true });
  for (let count = 1; count <= 25; count += 1) {
    await message.fill(fixture.prompt);
    await send.click();
    await expect(replies).toHaveCount(count);
  }
  const notice = page.getByText('This chat has reached its local history limit.', { exact: false });
  await expect(notice).toHaveCount(0);
  await message.fill(fixture.prompt);
  await page.reload();
  await expect(replies).toHaveCount(25);
  await expect(message).toHaveText(fixture.prompt);
  await expect(send).toHaveAttribute('aria-disabled', 'false');
  await send.click();
  await expect(replies).toHaveCount(26);
  await message.fill('Private draft');

  await page.route('**/graphql', async (route) => {
    const request = route.request().postDataJSON() as { query?: string } | null;
    if (request?.query?.includes('query Me {') !== true) return route.fallback();
    await route.fulfill({ json: { data: { me: { id: '0190a000-0000-7000-8000-000000000099', username: 'other', totpEnabled: true } } } });
  });
  await page.reload();
  await expect(page.getByText('What can I help with?')).toBeVisible();
  await expect(replies).toHaveCount(0);
  await expect(message).toHaveText('');
  await expect(notice).toHaveCount(0);
});

test('Code keeps its draft while Settings is open and ignores hidden shortcuts', async ({ context, page }) => {
  await installDesktopShell(context, EVERY_STATE);
  const hub = await installSyntheticHub(context);
  await hub.signIn();
  await page.goto(`${HUB_ORIGIN}/code`);
  const nav = page.locator('#main-nav');
  const inbox = page.getByRole('complementary', { name: 'Threads of this computer' });
  await inbox.getByRole('button', { name: 'New thread' }).click();
  const draft = page.getByRole('textbox', { name: /message|prompt/i });
  await draft.fill('Retain this draft');
  await nav.getByRole('link', { name: 'Settings' }).click();
  await expect(page.locator('#settings-search')).toBeVisible();
  await page.keyboard.press('Control+k');
  await expect(page.getByRole('dialog', { name: 'Command palette' })).toHaveCount(0);
  await page.goBack();
  await expect(draft).toHaveText('Retain this draft');
});

test('shows the signed-in hub catalog when the desktop address cannot list models', async ({ context, page }) => {
  await installDesktopShell(context, EVERY_STATE);
  await (await installSyntheticHub(context)).signIn();
  await page.route('**/graphql', async (route) => {
    const request = route.request().postDataJSON() as { query?: string } | null;
    if (!request?.query?.includes('query ChatCatalog')) return route.fallback();
    await route.fulfill({ json: { data: { modelAddressModels: [{ id: 'hub-model' }] } } });
  });
  await openChat(page);
  const composer = page.getByRole('form', { name: 'Chat composer' });
  await expect(composer.getByRole('button', { name: 'Model, hub-model' })).toBeVisible();
  await expect(composer.getByRole('alert')).toContainText('Showing hub models only');
  await composer.getByRole('textbox').fill('Keep this draft');
  await expect(composer.getByRole('button', { name: 'Send', exact: true })).toBeDisabled();
});

test('the Local picker keeps a Code draft while opening Chat and selecting a supervised agent', async ({ context, page }) => {
  const fixture = { model: 'lab/qwen:7b', prompt: 'Hello', reply: 'Hello.' };
  await installDesktopShell(context, { ...EVERY_STATE, plainChat: fixture });
  const hub = await installSyntheticHub(context, {});
  await hub.signIn();
  await page.goto(`${HUB_ORIGIN}/code`);
  await page.getByRole('complementary', { name: 'Threads of this computer' }).getByRole('button', { name: 'New thread' }).click();
  const draft = page.getByRole('textbox', { name: /message|prompt/i });
  await draft.fill('Keep this draft');
  const local = async () => {
    await page.getByRole('button', { name: /^Claude Code default/ }).click();
    await page.getByRole('button', { name: 'Local', exact: true }).click();
    await page.getByRole('option', { name: /lab\/qwen/ }).click();
  };
  await local();
  await page.getByRole('button', { name: 'Open in Chat' }).click();
  await page.getByRole('button', { name: 'Model, ' + fixture.model, exact: true }).click();
  const picker = page.getByRole('dialog', { name: 'Model' });
  const search = picker.getByRole('combobox', { name: 'Search models' });
  await search.fill('qwen');
  await expect(picker.getByRole('listbox', { name: 'Models' }).getByRole('option')).toHaveCount(1);
  await expect(picker.getByRole('button', { name: /Claude Code|Codex/ })).toHaveCount(0);
  await expect(picker.getByRole('button', { name: 'Download…' })).toBeVisible();
  await search.press('Enter');
  await expect(picker).toHaveCount(0);
  await page.getByRole('button', { name: 'Code mode' }).click();
  await expect(draft).toHaveText('Keep this draft');
  await local();
  await page.getByRole('button', { name: 'Use in Claude Code' }).click();
  await expect(page.getByRole('button', { name: fixture.model })).toBeVisible();
  await expect(draft).toHaveText('Keep this draft');
});

test('a failed Messages check keeps the draft and leaves Codex available', async ({ context, page }) => {
  const fixture = {
    model: '@ollama/lab:7b', prompt: 'Hello', reply: 'Hello.', responsesOnly: true,
    metadata: { runtime: 'Ollama', context: 8192, bytes: 4 * 1024 ** 3 },
  };
  await installDesktopShell(context, { ...EVERY_STATE, plainChat: fixture });
  const hub = await installSyntheticHub(context, {});
  await hub.signIn();
  await page.goto(`${HUB_ORIGIN}/code`);
  await page.getByRole('complementary', { name: 'Threads of this computer' }).getByRole('button', { name: 'New thread' }).click();
  const draft = page.getByRole('textbox', { name: /message|prompt/i });
  await draft.fill('Use Codex');
  await page.getByRole('button', { name: /^Claude Code default/ }).click();
  await page.getByRole('button', { name: 'Local', exact: true }).click();
  await page.getByRole('option', { name: /lab:7b/ }).click();
  await expect(page.getByRole('region', { name: 'Local model' })).toContainText('VRAM');
  await expect(page.getByRole('button', { name: 'Unload', exact: true })).toBeVisible();
  await page.getByLabel('Ollama model', { exact: true }).fill('fixture:7b');
  await page.getByRole('button', { name: 'Download…' }).click();
  await expect(page.getByRole('button', { name: 'Confirm download' })).toBeVisible();
  await page.getByRole('button', { name: 'Back', exact: true }).click();
  await page.getByRole('button', { name: 'Use in Claude Code' }).click();
  await expect(page.getByText(/Tool check failed.*Messages/)).toBeVisible();
  await page.getByRole('button', { name: 'Use in Codex' }).click();
  await expect(page.getByRole('button', { name: /lab:7b/ })).toBeVisible();
  await expect(draft).toHaveText('Use Codex');
});

test('keeps drafts separate and finds a saved conversation by reply text', async ({ context, page }) => {
  const fixture = { model: 'local-model', prompt: 'First question', reply: 'A searchable detail.' };
  await installDesktopShell(context, { ...EVERY_STATE, plainChat: fixture });
  await (await installSyntheticHub(context)).signIn();
  await openChat(page);
  const composer = page.getByRole('form', { name: 'Chat composer' });
  const message = composer.getByRole('textbox', { name: 'Message' });
  await message.fill(fixture.prompt);
  await composer.getByRole('button', { name: 'Send', exact: true }).click();
  const reply = page.getByRole('article', { name: 'Reply from ' + fixture.model });
  await expect(reply).toContainText(fixture.reply);
  const sidebar = page.getByRole('complementary', { name: 'Conversations' });
  await sidebar.getByRole('button', { name: 'New chat', exact: true }).click();
  await expect(reply).toHaveCount(0);
  await message.fill('Another draft');
  await page.reload();
  await expect(message).toHaveText('Another draft');
  const search = sidebar.getByRole('searchbox');
  await search.fill('searchable detail');
  const saved = sidebar.getByRole('navigation').getByRole('button', { name: /^Open chat/ });
  await expect(saved).toHaveCount(1);
  await saved.click();
  await expect(reply).toContainText(fixture.reply);
  await expect(message).toHaveText('');
  await search.clear();
  await sidebar.getByRole('button', { name: 'Open chat Another draft' }).click();
  await expect(message).toHaveText('Another draft');
});

test('keeps its layout after the Library page and offers every action of a saved chat', async ({ context, page }) => {
  const fixture = { model: 'local-model', prompt: 'First question', reply: 'A reply.' };
  await installDesktopShell(context, { ...EVERY_STATE, plainChat: fixture });
  await (await installSyntheticHub(context, { fixtures: (loaded) => ({ ...loaded, extensionsOn: ['library'] }) })).signIn();
  await page.goto(`${HUB_ORIGIN}/library`);
  await expect(page.locator('.library')).toBeVisible();
  await page.getByRole('navigation', { name: 'Main' }).getByRole('link', { name: /^Code(?:\s|$)/ }).click();
  await page.getByRole('button', { name: 'Chat mode', exact: true }).click();
  const sidebar = page.getByRole('complementary', { name: 'Conversations' });
  const search = sidebar.getByRole('searchbox');
  await expect(search).toBeVisible();
  expect((await search.boundingBox())?.height).toBeLessThan(48);
  await expect(page.locator('input[type="file"]:visible')).toHaveCount(0);

  const composer = page.getByRole('form', { name: 'Chat composer' });
  await composer.getByRole('textbox', { name: 'Message' }).fill(fixture.prompt);
  await composer.getByRole('textbox', { name: 'Message' }).press('Enter');
  await expect(page.getByText(fixture.reply)).toBeVisible();
  await sidebar.getByRole('button', { name: 'Options for First question' }).click();
  for (const name of ['Rename or move…', 'Pin', 'Archive', 'Delete…']) await expect(page.getByRole('menuitem', { name, exact: true })).toBeVisible();
  await page.getByRole('menuitem', { name: 'Rename or move…' }).click();
  const renaming = page.getByRole('dialog', { name: 'Rename or move chat' });
  await renaming.getByLabel('Title').fill('Kept');
  await renaming.getByRole('button', { name: 'Save' }).click();
  await expect(page.getByRole('heading', { level: 1, name: 'Kept' })).toBeVisible();

  await page.setViewportSize({ width: 660, height: 700 });
  await expect(sidebar).toHaveCount(0);
  await page.getByRole('button', { name: 'Toggle the chat list' }).click();
  await sidebar.getByRole('button', { name: 'New chat', exact: true }).click();
  await expect(sidebar).toHaveCount(0);
  await expect(page.getByText('What can I help with?')).toBeVisible();
});
