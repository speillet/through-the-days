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
