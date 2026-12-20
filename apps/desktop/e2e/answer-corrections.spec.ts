import type { Page } from '@playwright/test';
import { entry, expect, expectNoSeriousViolations, openView, seedJournal, test } from './fixtures';

// Deliberate multilingual fixture preserves the answer's authored language and whitespace.
const ANSWER = 'I recieved teh parcel.\n\nUne pensée 日本語 🌿';
const CORRECTED = 'I received the parcel.\n\nUne pensée 日本語 🌿';

async function saved(page: Page) {
  await expect(page.getByRole('status', { name: 'Exercise save status' })).toHaveText('Saved');
}

async function worksheet(page: Page, connect = true) {
  await seedJournal(page, {
    active: [entry('2026-11-22', 'morning', 'Source journal writing stays local.')],
  });
  if (connect) {
    await openView(page, 'Settings');
    const settings = page.locator('section[data-section="ai"]');
    await settings.getByLabel('Claude API key').fill('synthetic-answer-correction-key');
    await settings.getByRole('button', { name: 'Save key' }).click();
    await expect(settings.getByText('Key saved. Claude accepted it.')).toBeVisible();
  }
  await openView(page, 'CBT & ACT Exercises');
  await page.getByRole('button', { name: 'New thought record' }).click();
  const field = page.getByRole('textbox', { name: 'Your answer', exact: true });
  await field.fill(ANSWER);
  await page.getByRole('button', { name: 'Save now' }).click();
  await saved(page);
  return field;
}

async function review(page: Page) {
  await page.getByRole('button', { name: 'Check spelling and grammar' }).click();
  await page.getByRole('dialog').getByRole('button', { name: 'Send', exact: true }).click();
  const region = page.getByRole('region', { name: 'Suggested corrections' });
  await expect(region).toBeVisible();
  return region;
}

test('previews only the selected worksheet answer and retains accepted text after an offline reopen', async ({
  page,
}) => {
  const field = await worksheet(page);
  await page.getByRole('button', { name: 'Check spelling and grammar' }).click();
  const dialog = page.getByRole('dialog', { name: 'Send this worksheet answer to Claude Opus 5.5?' });
  expect(await dialog.getByLabel('Text that will be sent').textContent()).toBe(ANSWER);
  await expect(dialog).toContainText("Only this answer's text");
  await expect(dialog).not.toContainText('Source journal writing stays local.');
  await expectNoSeriousViolations(page, 'Worksheet correction exact consent');
  await dialog.getByRole('button', { name: 'Cancel' }).click();
  await expect(field).toHaveValue(ANSWER);
  const corrections = await review(page);
  await expectNoSeriousViolations(page, 'Worksheet correction review');
  await corrections.getByRole('button', { name: 'Accept all' }).click();
  await expect(field).toHaveValue(CORRECTED);
  await saved(page);
  await corrections.getByRole('button', { name: 'Close review' }).click();
  await page.getByRole('button', { name: 'Pause', exact: true }).click();
  await expect(page.getByRole('button', { name: 'Resume thought record' })).toBeVisible();
  await page.reload();
  await openView(page, 'CBT & ACT Exercises');
  await page.getByRole('button', { name: 'Resume thought record' }).click();
  await expect(page.getByRole('textbox', { name: 'Your answer', exact: true })).toHaveValue(CORRECTED);
  await page.getByRole('button', { name: 'Return to Journal' }).click();
  await expect(page.getByRole('textbox', { name: /^Morning journal/ })).toHaveText(
    'Source journal writing stays local.',
  );
});

test('undoes one accepted answer batch and keeps another stage independent', async ({ page }) => {
  const field = await worksheet(page);
  const corrections = await review(page);
  await corrections.getByRole('button', { name: 'Accept all' }).click();
  await saved(page);
  await field.focus();
  await page.keyboard.press('Meta+z');
  await expect(field).toHaveValue(ANSWER);
  await expect(corrections.getByRole('button', { name: 'Accept all' })).toBeVisible();
  await page.keyboard.press('Meta+Shift+z');
  await expect(field).toHaveValue(CORRECTED);
  await expect(corrections.getByText('Accepted', { exact: true })).toHaveCount(2);
  await saved(page);
  await page.getByRole('button', { name: 'Next', exact: true }).click();
  await expect(page.getByRole('heading', { name: /What emotions did you notice/ })).toBeVisible();
  await expect(field).toHaveValue('');
  await expect(corrections).toHaveCount(0);
  await expect(page.getByRole('button', { name: 'Undo answer edit' })).toBeDisabled();
  await page.getByRole('button', { name: 'Previous', exact: true }).click();
  await expect(field).toHaveValue(CORRECTED);
});

test('keeps intensities and the separate next step under manual control while accepting a correction', async ({
  page,
}) => {
  const field = await worksheet(page);
  await page.getByRole('button', { name: 'Afterwards', exact: true }).click();
  await expect(page.getByRole('heading', { name: /How do you feel now/ })).toBeVisible();
  await field.fill(ANSWER);
  await page.getByLabel('Emotion intensity (0–10), optional').selectOption('4');
  const next = page.getByRole('textbox', { name: 'A small step you might try, optional' });
  await next.fill('An independent action, not part of this request.');
  await page.getByRole('button', { name: 'Check spelling and grammar' }).click();
  const dialog = page.getByRole('dialog');
  expect(await dialog.getByLabel('Text that will be sent').textContent()).toBe(ANSWER);
  await expect(dialog).not.toContainText('An independent action');
  await dialog.getByRole('button', { name: 'Send', exact: true }).click();
  const corrections = page.getByRole('region', { name: 'Suggested corrections' });
  await expect(corrections).toBeVisible();
  await page.getByLabel('Emotion intensity (0–10), optional').selectOption('7');
  await corrections.getByRole('button', { name: 'Accept all' }).click();
  await expect(field).toHaveValue(CORRECTED);
  await expect(page.getByLabel('Emotion intensity (0–10), optional')).toHaveValue('7');
  await expect(next).toHaveValue('An independent action, not part of this request.');
  await saved(page);
  await expect(page.getByText('In progress', { exact: false }).first()).toBeVisible();
});

test('keeps manual answers and one locally opened support disclosure available without a correction model', async ({
  page,
}) => {
  const field = await worksheet(page, false);
  await expect(page.getByRole('button', { name: 'Check spelling and grammar' })).toHaveCount(0);
  const support = page.locator('summary').filter({ hasText: 'Human support · France' });
  await expect(support).toHaveCount(1);
  await expect(support.locator('..')).not.toHaveAttribute('open');
  await support.click();
  await expect(support.locator('..').getByRole('link', { name: /support information/ })).toBeVisible();
  await expect(field).toHaveValue(ANSWER);
  await expectNoSeriousViolations(page, 'Offline thought record and local support');
});
