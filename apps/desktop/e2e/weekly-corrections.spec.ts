import type { Page } from '@playwright/test';
import { entry, expect, expectNoSeriousViolations, openView, seedJournal, test } from './fixtures';

// Deliberate multilingual fixture preserves blank lines and authored scripts.
const NOTES = 'I recieved teh parcel.\n\nUne note 日本語 🌿';
const PARTIAL = 'I recieved the parcel.\n\nUne note 日本語 🌿';
const CORRECTED = 'I received the parcel.\n\nUne note 日本語 🌿';

async function weeklyNotes(page: Page, connect = true) {
  await seedJournal(page, { active: [entry('2026-11-22', 'morning', 'Synthetic source stays local.')] });
  if (connect) {
    await openView(page, 'Settings');
    const settings = page.locator('section[data-section="ai"]');
    await settings.getByLabel('Claude API key').fill('synthetic-weekly-corrections-key');
    await settings.getByRole('button', { name: 'Save key' }).click();
    await expect(settings.getByText('Key saved. Claude accepted it.')).toBeVisible();
  }
  await openView(page, 'Weekly Review');
  const field = page.getByRole('textbox', { name: 'Your notes' });
  await field.fill(NOTES);
  await saved(page);
  return field;
}

async function saved(page: Page) {
  await expect(page.getByRole('status', { name: 'Notes save status' })).toHaveText('Saved');
}

async function reviewNotes(page: Page) {
  await page.getByRole('button', { name: 'Check spelling and grammar' }).click();
  await page.getByRole('dialog').getByRole('button', { name: 'Send' }).click();
  const review = page.getByRole('region', { name: 'Suggested corrections' });
  await expect(review).toBeVisible();
  return review;
}

test('previews only weekly notes and persists only accepted corrections without changing journal sources', async ({
  page,
}) => {
  const field = await weeklyNotes(page);
  await page.getByRole('button', { name: 'Check spelling and grammar' }).click();
  const dialog = page.getByRole('dialog', { name: 'Send these weekly notes to Claude Opus 5.5?' });
  await expect(dialog).toContainText('Only these weekly notes');
  expect(await dialog.getByLabel('Text that will be sent').textContent()).toBe(NOTES);
  await expect(dialog).not.toContainText('Synthetic source stays local.');
  await expectNoSeriousViolations(page, 'Weekly correction exact consent');
  await dialog.getByRole('button', { name: 'Cancel' }).click();
  await expect(field).toHaveValue(NOTES);
  const review = await reviewNotes(page);
  await expectNoSeriousViolations(page, 'Weekly correction review');
  await review.getByRole('button', { name: 'Accept “teh” to “the”' }).click();
  await review.getByRole('button', { name: 'Reject “recieved” to “received”' }).click();
  await expect(field).toHaveValue(PARTIAL);
  await saved(page);
  await review.getByRole('button', { name: 'Close review' }).click();
  await page.reload();
  await openView(page, 'Weekly Review');
  await expect(page.getByRole('textbox', { name: 'Your notes' })).toHaveValue(PARTIAL);
  await openView(page, 'Today');
  await expect(page.getByRole('textbox', { name: /^Morning journal/ })).toHaveText(
    'Synthetic source stays local.',
  );
});

test('accepts a notes batch as one undo step, redoes it and keeps another week independent', async ({
  page,
}) => {
  const field = await weeklyNotes(page);
  const review = await reviewNotes(page);
  await review.getByRole('button', { name: 'Accept all' }).click();
  await expect(field).toHaveValue(CORRECTED);
  await saved(page);
  await field.focus();
  await page.keyboard.press('Meta+z');
  await expect(field).toHaveValue(NOTES);
  await expect(review.getByRole('button', { name: 'Accept all' })).toBeVisible();
  await page.keyboard.press('Meta+Shift+z');
  await expect(field).toHaveValue(CORRECTED);
  await expect(review.getByText('Accepted', { exact: true })).toHaveCount(2);
  await saved(page);
  await page.getByRole('button', { name: 'Next week' }).click();
  await expect(
    page.getByRole('heading', { name: 'Monday 23 November 2026 to Sunday 29 November 2026' }),
  ).toBeVisible();
  await expect(page.getByRole('textbox', { name: 'Your notes' })).toHaveValue('');
  await expect(review).toHaveCount(0);
  await expect(page.getByRole('button', { name: 'Undo notes edit' })).toBeDisabled();
});

test('keeps correction-free writing and requested local human support available without a provider', async ({
  page,
}) => {
  const field = await weeklyNotes(page, false);
  await expect(page.getByRole('button', { name: 'Check spelling and grammar' })).toHaveCount(0);
  const support = page
    .locator('details')
    .filter({ has: page.locator('summary', { hasText: 'Human support · France' }) });
  await expect(support).not.toHaveAttribute('open');
  await support.locator('summary').click();
  await expect(support.getByRole('link', { name: /support information/ })).toBeVisible();
  await expect(field).toHaveValue(NOTES);
  await expectNoSeriousViolations(page, 'Offline weekly writing and requested local support');
});
