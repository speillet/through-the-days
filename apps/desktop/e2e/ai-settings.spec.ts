// Connecting Claude in Settings, in the browser preview. Its synthetic provider answers
// without any network access, and the fixture fails the test if the page tries to reach
// another host. The key is synthetic and never stored by the preview.

import {
  expect,
  expectNoSeriousViolations,
  openView,
  seedJournal,
  storedJournal,
  test,
} from './fixtures';

const KEY = 'synthetic-test-key-0001';

test('saves a Claude key, offers tested models with the default chosen, and removes the key', async ({ page }) => {
  await seedJournal(page, {});
  await openView(page, 'Settings');
  const section = page.locator('section[data-section="ai"]');
  await section.getByRole('heading', { level: 2, name: 'AI assistance' }).scrollIntoViewIfNeeded();
  await expect(section).toContainText('No key saved');

  await section.getByLabel('Claude API key').fill(KEY);
  await section.getByRole('button', { name: 'Save key' }).click();
  await expect(section.getByText('Key saved. Claude accepted it.')).toBeVisible();
  await expect(section.getByLabel('Claude API key')).toHaveCount(0);
  const models = section.getByRole('group', { name: 'Model' });
  await expect(models.getByRole('radio', { name: /Claude Opus 5\.5/ })).toBeChecked();
  await expect(models.getByRole('radio', { name: /Haiku/ })).toHaveCount(0);

  await models.getByRole('radio', { name: /Claude Sonnet 5\.5/ }).check();
  await expect(models.getByRole('radio', { name: /Claude Sonnet 5\.5/ })).toBeChecked();

  // The choice survives a restart; the key is in no stored state and nowhere on the page.
  await page.reload();
  await openView(page, 'Settings');
  await expect(section.getByText('Key saved', { exact: true })).toBeVisible();
  await expect(section.getByRole('radio', { name: /Claude Sonnet 5\.5/ })).toBeChecked();
  const stored = await page.evaluate(() => JSON.stringify({ ...window.localStorage }));
  expect(stored).not.toContain(KEY);
  expect(await page.content()).not.toContain(KEY);
  expect(JSON.stringify(await storedJournal(page))).not.toContain('claude');

  await section.getByRole('button', { name: 'Remove key' }).click();
  await expect(section.getByText('The key was removed from macOS Keychain.', { exact: false })).toBeVisible();
  await expect(section).toContainText('No key saved');
  await expect(section.getByRole('heading', { level: 3, name: 'Model' })).toHaveCount(0);
});

test('keeps AI off when Claude does not accept the key', async ({ page }) => {
  await seedJournal(page, {});
  await openView(page, 'Settings');
  const section = page.locator('section[data-section="ai"]');
  await section.getByLabel('Claude API key').fill('synthetic-rejected-key-0002');
  await section.getByRole('button', { name: 'Save key' }).click();
  await expect(section.getByRole('alert')).toContainText('Claude did not accept this key.');
  await expect(section.getByRole('heading', { level: 3, name: 'Model' })).toHaveCount(0);
  await expect(section.getByRole('button', { name: 'Replace key…' })).toBeVisible();
  await expect(section.getByRole('button', { name: 'Remove key' })).toBeVisible();
});


// Keep each accessibility audit independent of the save/select/restart/remove journey.
// This preserves both audited states within the existing whole-test deadline on CI.
test('AI assistance without a key has no serious accessibility violations', async ({page})=>{
  await seedJournal(page,{});await openView(page,'Settings');
  const section=page.locator('section[data-section="ai"]');
  await section.getByRole('heading',{level:2,name:'AI assistance'}).scrollIntoViewIfNeeded();
  await expect(section).toContainText('No key saved');
  await expectNoSeriousViolations(page,'AI assistance without a key');
});
test('AI assistance with a synthetic connected key has no serious accessibility violations', async ({page})=>{
  await seedJournal(page,{});await openView(page,'Settings');
  const section=page.locator('section[data-section="ai"]');
  await section.getByLabel('Claude API key').fill(KEY);
  await section.getByRole('button',{name:'Save key'}).click();
  await expect(section.getByText('Key saved. Claude accepted it.')).toBeVisible();
  await expectNoSeriousViolations(page,'AI assistance with a key');
});
