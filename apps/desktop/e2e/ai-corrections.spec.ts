// Spelling and grammar corrections of Today's writing, in the browser preview. Its synthetic
// provider answers without any network access, and the fixture fails the test if the page
// tries to reach another host. Every text and key is synthetic.

import {
  entry,
  expect,
  expectNoSeriousViolations,
  openView,
  seedJournal,
  storedJournal,
  test,
} from './fixtures';

test('previews the exact text, then applies only the accepted corrections', async ({ page }) => {
  await seedJournal(page, {
    active: [entry('2026-11-22', 'morning', 'I recieved teh parcel this morning.')],
  });
  await openView(page, 'Settings');
  const settings = page.locator('section[data-section="ai"]');
  await settings.getByLabel('Claude API key').fill('synthetic-test-key-0001');
  await settings.getByRole('button', { name: 'Save key' }).click();
  await expect(settings.getByText('Key saved. Claude accepted it.')).toBeVisible();

  await openView(page, 'Today');
  await page.getByRole('button', { name: 'Check spelling and grammar' }).click();
  const dialog = page.getByRole('dialog', { name: 'Send this writing to Claude Opus 5.5?' });
  await expect(dialog).toContainText('Claude, by Anthropic');
  await expect(dialog.getByLabel('Text that will be sent')).toHaveText('I recieved teh parcel this morning.');
  await expect(dialog).toContainText('35 characters');
  await expectNoSeriousViolations(page, 'Correction send preview');
  await dialog.getByRole('button', { name: 'Send' }).click();

  const review = page.getByRole('region', { name: 'Suggested corrections' });
  await expect(review.getByRole('listitem')).toHaveCount(2);
  await expectNoSeriousViolations(page, 'Correction review');
  await review.getByRole('button', { name: 'Accept “teh” to “the”' }).click();
  await review.getByRole('button', { name: 'Reject “recieved” to “received”' }).click();
  const editor = page.getByRole('textbox', { name: /^Morning journal/ });
  await expect(editor).toHaveText('I recieved the parcel this morning.');
  await expect(page.getByText('Saved', { exact: true })).toBeVisible();
  await review.getByRole('button', { name: 'Close review' }).click();
  await expect(review).toHaveCount(0);

  const stored = await storedJournal(page);
  expect(JSON.stringify(stored.journal.entries[0].entry.document)).toBe(
    JSON.stringify({
      type: 'doc',
      content: [{ type: 'paragraph', content: [{ type: 'text', text: 'I recieved the parcel this morning.' }] }],
    }),
  );
});

test('offers no correction action without a connected provider', async ({ page }) => {
  await seedJournal(page, { active: [entry('2026-11-22', 'morning', 'I recieved teh parcel.')] });
  await openView(page, 'Today');
  await expect(page.getByRole('textbox', { name: /^Morning journal/ })).toBeVisible();
  await expect(page.getByRole('button', { name: 'Check spelling and grammar' })).toHaveCount(0);
});

test('keeps the selected OpenAI model across restart and requires fresh consent for a second provider', async ({ page }) => {
  await seedJournal(page, { active: [entry('2026-11-22', 'morning', 'I recieved teh parcel.')] });
  await openView(page, 'Settings');
  const settings = page.locator('section[data-section="ai"]');
  const key = 'synthetic-openai-key';
  await settings.getByLabel('OpenAI API key').fill(key);
  await settings.getByRole('button', { name: 'Save OpenAI key' }).click();
  const model = settings.getByRole('combobox', { name: 'OpenAI correction model' });
  await model.selectOption('synthetic-proofreader');
  await expect(model).toHaveValue('synthetic-proofreader');
  expect(await page.evaluate(() => JSON.stringify(localStorage))).not.toContain(key);
  await page.reload();
  await openView(page, 'Today');
  const check = page.getByRole('button', { name: 'Check spelling and grammar' });
  await check.click();
  const dialog = page.getByRole('dialog');
  await expect(dialog).toHaveAccessibleName('Send this writing to Synthetic proofreader?');
  await expect(dialog).toContainText('billed to your OpenAI account');
  await expect(dialog.getByLabel('Text that will be sent')).toHaveText('I recieved teh parcel.');
  await dialog.getByRole('button', { name: 'Cancel' }).click();
  await openView(page, 'Settings');
  await settings.getByLabel('Claude API key').fill('synthetic-claude-key');
  await settings.getByRole('button', { name: 'Save key' }).click();
  await expect(settings.getByText('Key saved. Claude accepted it.')).toBeVisible();
  await openView(page, 'Today');
  await check.click();
  await dialog.getByRole('combobox', { name: 'Correction provider' }).selectOption('openai');
  await expect(dialog).toHaveAccessibleName('Send this writing to Synthetic proofreader?');
  await expectNoSeriousViolations(page, 'Choice of correction provider');
  await dialog.getByRole('button', { name: 'Send' }).click();
  await page.getByRole('button', { name: 'Accept all' }).click();
  await expect(page.getByRole('textbox', { name: /^Morning journal/ })).toHaveText('I received the parcel.');
  await expect(page.getByText('Saved', { exact: true })).toBeVisible();
});

test('discloses the OpenRouter route and preserves the exact choice until key removal', async ({ page }) => {
  const text = 'I recieved teh parcel.';
  const key = 'synthetic-router-key';
  const model = 'example/proofreader-2';
  await seedJournal(page, { active: [entry('2026-11-22', 'morning', text)] });
  await openView(page, 'Settings');
  const settings = page.locator('section[data-section="ai"]');
  await settings.getByLabel('OpenRouter API key').fill(key);
  await settings.getByRole('button', { name: 'Save OpenRouter key' }).click();
  const choice = settings.getByRole('combobox', { name: 'OpenRouter correction model' });
  await choice.selectOption(model);
  await expect(choice).toHaveValue(model);
  await expect(settings.getByLabel('Replace OpenRouter API key')).toHaveValue('');
  expect(await page.evaluate(() => JSON.stringify(localStorage))).not.toContain(key);
  await page.reload();
  await openView(page, 'Today');
  const check = page.getByRole('button', { name: 'Check spelling and grammar' });
  await check.click();
  const dialog = page.getByRole('dialog');
  await expect(dialog).toContainText(model);
  await expect(dialog).toContainText('OpenRouter sends this text to example');
  await expect(dialog).toContainText('billed to your OpenRouter account');
  await expect(dialog.getByLabel('Text that will be sent')).toHaveText(text);
  await expectNoSeriousViolations(page, 'OpenRouter correction preview');
  await dialog.getByRole('button', { name: 'Cancel' }).click();
  const writing = page.getByRole('textbox', { name: /^Morning journal/ });
  await expect(writing).toHaveText(text);
  await check.click();
  await dialog.getByRole('button', { name: 'Send' }).click();
  await expect(page.getByRole('region', { name: 'Suggested corrections' })).toBeVisible();
  await expect(writing).toHaveText(text);
  await page.getByRole('button', { name: 'Accept all' }).click();
  await expect(writing).toHaveText('I received the parcel.');
  await expect(page.getByText('Saved', { exact: true })).toBeVisible();
  await openView(page, 'Settings');
  await settings.getByRole('button', { name: 'Remove OpenRouter key' }).click();
  await expect(settings.getByText('No OpenRouter key saved')).toBeVisible();
  await openView(page, 'Today');
  await expect(writing).toHaveText('I received the parcel.');
  await expect(check).toHaveCount(0);
});
