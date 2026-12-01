// Writing on Today: keyboard-only writing with exact recovery after a restart,
// skipping every check-in stage, independent Morning and Evening observations,
// Gentle view, and meaning carried by text rather than colour.

import type { Page } from '@playwright/test';
import type { Entry } from '../src/api/types';
import { documentText as plainText } from '../src/domain/entry';
import { MEMORY_STORAGE_KEY } from '../src/api/memory-key';
import { entry, expect, openView, seedJournal, storedJournal, tabTo, test } from './fixtures';

const TODAY = '2026-11-22';
const EMOTION_WORDS_BY_FAMILY = [
  {
    label: 'Unpleasant, higher energy',
    words: ['Anxious', 'Worried', 'Frustrated', 'Tense', 'Irritated', 'Annoyed', 'Stressed', 'Panicked', 'Angry'],
  },
  {
    label: 'Pleasant, higher energy',
    words: ['Joyful', 'Excited', 'Curious', 'Motivated', 'Proud', 'Energised', 'Inspired', 'Confident', 'Hopeful'],
  },
  {
    label: 'Unpleasant, lower energy',
    words: ['Sad', 'Melancholy', 'Down', 'Tired', 'Exhausted', 'Discouraged', 'Lonely', 'Gloomy', 'Unmotivated'],
  },
  {
    label: 'Pleasant, lower energy',
    words: ['Calm', 'Relaxed', 'Serene', 'Peaceful', 'Grateful', 'Content', 'Comforted', 'Tranquil', 'At Ease'],
  },
] as const;

function journalPage(page: Page, slot: 'Morning' | 'Evening' = 'Morning') {
  return page.getByRole('textbox', { name: new RegExp(`^${slot} journal, Sunday 22 November 2026`) });
}

function saveStatus(page: Page) {
  return page.getByRole('status').filter({ hasText: /^(Saving…|Saved|Couldn't save)$/ });
}

function checkIn(page: Page) {
  return page.getByRole('region', { name: 'Check-in' });
}

async function expectWritingBeforeCheckIn(page: Page) {
  const writing = page.getByRole('region', { name: 'Morning journal', exact: true });
  const reflection = checkIn(page);
  await expect(writing).toBeVisible();
  await expect(reflection).toBeVisible();
  const precedes = await writing.evaluate(
    (element, other) => other !== null && Boolean(element.compareDocumentPosition(other) & Node.DOCUMENT_POSITION_FOLLOWING),
    await reflection.elementHandle(),
  );
  expect(precedes, 'writing precedes optional reflection in document order').toBe(true);
  const writingBox = await writing.boundingBox();
  const reflectionBox = await reflection.boundingBox();
  if (!writingBox || !reflectionBox) throw new Error('Writing and check-in must both have visible layout bounds.');
  expect(writingBox.y + writingBox.height, 'writing is above optional reflection').toBeLessThanOrEqual(reflectionBox.y);
}

/** The saved writing as plain text, extracted as journal-core's document_text does. */
function documentText(entry: Entry): string {
  return plainText(entry.document);
}

async function savedEntries(page: Page): Promise<Entry[]> {
  const journal = await storedJournal(page);
  return journal.journal.entries.filter((item) => item.trashedAt === null).map((item) => item.entry);
}

/** Chooses a score with the keyboard; the visible number is decoration for the radio. */
async function chooseScore(page: Page, scale: string, option: RegExp) {
  const radio = page.getByRole('group', { name: scale }).getByRole('radio', { name: option });
  await radio.focus();
  await page.keyboard.press('Space');
  await expect(radio).toBeChecked();
}

test('writes with the keyboard alone and recovers the exact text after a restart', async ({ page }) => {
  // Deliberate multilingual synthetic fixture: French words with accents and an emoji.
  const words = 'Fixture fictive : une journée paisible au bord du canal, café crème et pluie fine 🌿 — à bientôt !';
  await page.goto('/');
  await expect(page.getByRole('navigation', { name: 'Main' })).toBeVisible();

  const todayInRail = page.getByRole('navigation', { name: 'Main' }).getByRole('button', { name: 'Today' });
  await tabTo(page, todayInRail);
  expect(await todayInRail.evaluate((element) => getComputedStyle(element).outlineStyle)).not.toBe('none');
  await page.keyboard.press('Enter');

  await expectWritingBeforeCheckIn(page);
  const selectedDepth = page.getByRole('group', { name: 'Writing depth' }).getByRole('radio', { checked: true });
  await tabTo(page, selectedDepth);
  await page.keyboard.press('Tab');
  await expect(page.getByRole('button', { name: 'Bold', exact: true })).toBeFocused();
  await page.keyboard.press('Tab');
  await expect(journalPage(page)).toBeFocused();

  const writeDirectly = checkIn(page).getByRole('button', { name: 'Write directly' });
  await tabTo(page, writeDirectly);
  expect(await writeDirectly.evaluate((element) => getComputedStyle(element).outlineStyle)).not.toBe('none');
  await page.keyboard.press('Enter');
  await expect(journalPage(page)).toBeFocused();

  await page.keyboard.type(words);
  await page.keyboard.press('ControlOrMeta+s');
  await expect(saveStatus(page)).toHaveText('Saved');

  await page.reload();
  await expect(journalPage(page)).toHaveText(words);
  await expectWritingBeforeCheckIn(page);
  const [saved] = await savedEntries(page);
  expect(documentText(saved)).toBe(words);
  expect(saved).toMatchObject({ date: TODAY, slot: 'morning', mood: null, energy: null, complete: false });
});

test('skips every check-in stage and writes straight away, inventing no answers', async ({ page }) => {
  await page.goto('/');
  const region = checkIn(page);
  await expect(region).toBeVisible();
  for (let stage = 0; stage < 10 && (await region.getByRole('button', { name: 'Skip' }).count()) > 0; stage += 1) {
    await region.getByRole('button', { name: 'Skip' }).click();
  }
  await expect(region.getByRole('heading', { name: 'Check-in finished' })).toBeVisible();
  await region.getByRole('button', { name: 'Start writing' }).click();
  await expect(journalPage(page)).toBeFocused();

  await page.keyboard.type('Fictional words written after skipping the check-in.');
  await expect(saveStatus(page)).toHaveText('Saved', { timeout: 10_000 });
  const [saved] = await savedEntries(page);
  expect(saved).toMatchObject({
    mood: null,
    energy: null,
    pride: null,
    progress: null,
    emotion: '',
    anotherEmotion: '',
    actions: [],
    wins: [],
    reflection: { intention: '', proudOf: '', difficulty: '', nextStep: '', helped: '', learned: '' },
  });
});

test('keeps Morning 2/3 and Evening 7/6 independent after a restart', async ({ page }) => {
  await page.goto('/');
  await chooseScore(page, 'Mood', /^2,/);
  await chooseScore(page, 'How is my energy?', /^3,/);
  await expect(saveStatus(page)).toHaveText('Saved', { timeout: 10_000 });

  await page.getByRole('tab', { name: /^Evening/ }).click();
  await chooseScore(page, 'Mood', /^7,/);
  await chooseScore(page, 'How is my energy?', /^6,/);
  await expect(saveStatus(page)).toHaveText('Saved', { timeout: 10_000 });

  await page.reload();
  await expect(page.getByRole('group', { name: 'Mood' }).getByRole('radio', { name: /^2,/ })).toBeChecked();
  await expect(
    page.getByRole('group', { name: 'How is my energy?' }).getByRole('radio', { name: /^3,/ }),
  ).toBeChecked();
  await page.getByRole('tab', { name: /^Evening/ }).click();
  await expect(page.getByRole('group', { name: 'Mood' }).getByRole('radio', { name: /^7,/ })).toBeChecked();
  await expect(
    page.getByRole('group', { name: 'How is my energy?' }).getByRole('radio', { name: /^6,/ }),
  ).toBeChecked();

  const entries = await savedEntries(page);
  expect(
    entries
      .map(({ slot, mood, energy, date }) => ({ slot, mood, energy, date }))
      .sort((a, b) => a.slot.localeCompare(b.slot)),
  ).toEqual([
    { slot: 'evening', mood: 7, energy: 6, date: TODAY },
    { slot: 'morning', mood: 2, energy: 3, date: TODAY },
  ]);
});

test('Gentle view hides score scales but keeps small wins, writing and the backup banner', async ({ page }) => {
  await seedJournal(page, { preferences: { gentle: true } });
  await expect(page.getByRole('group', { name: 'Backup status' })).toContainText('Set up backups');
  await expect(checkIn(page)).toBeVisible();
  await expect(page.getByRole('group', { name: 'Mood' })).toHaveCount(0);
  await expect(page.getByRole('group', { name: 'How is my energy?' })).toHaveCount(0);
  await expect(page.getByText(/About 30 seconds|About 5–10 minutes/)).toHaveCount(0);
  await expectWritingBeforeCheckIn(page);

  await checkIn(page).getByRole('button', { name: 'Small wins and pride' }).click();
  await expect(page.getByRole('group', { name: 'What did I manage to do, even if it felt small?' })).toBeVisible();
  await expect(page.getByRole('group', { name: 'How proud do I feel?' })).toHaveCount(0);
  await page.getByLabel('Add a small win').fill('Fictional win: watered the plants.');
  await page.getByRole('button', { name: 'Add', exact: true }).click();
  await expect(saveStatus(page)).toHaveText('Saved', { timeout: 10_000 });
  await expect(journalPage(page)).toBeVisible();

  await openView(page, 'Settings');
  const gentle = page.getByRole('switch', { name: 'Gentle view' });
  await gentle.focus();
  await page.keyboard.press('Space');
  await expect(gentle).not.toBeChecked();
  await openView(page, 'Today');
  await expect(page.getByRole('group', { name: 'Mood' })).toBeVisible();
  const [saved] = await savedEntries(page);
  expect(saved.wins).toEqual([
    expect.objectContaining({ text: 'Fictional win: watered the plants.', origin: 'manual' }),
  ]);
});

test('carries score and emotion meaning in words, not colour alone', async ({ page }) => {
  await page.goto('/');
  const mood = page.getByRole('group', { name: 'Mood' });
  await expect(mood.getByRole('radio')).toHaveCount(11);
  const names = await mood
    .getByRole('radio')
    .evaluateAll((radios) => radios.map((radio) => radio.getAttribute('aria-label')));
  expect(names).toEqual([
    '0, very unpleasant',
    '1, unpleasant',
    '2, unpleasant',
    '3, unpleasant',
    '4, unpleasant',
    '5, neutral',
    '6, pleasant',
    '7, pleasant',
    '8, pleasant',
    '9, pleasant',
    '10, very pleasant',
  ]);
  await chooseScore(page, 'Mood', /^5,/);
  await expect(mood).toContainText('Selected: 5, neutral');

  const cloud = page.getByRole('group', { name: 'Emotion word cloud' });
  await expect(cloud.getByRole('radio')).toHaveCount(36);
  for (const family of EMOTION_WORDS_BY_FAMILY) {
    const group = cloud.getByRole('group', { name: family.label, exact: true });
    await expect(group).toBeVisible();
    await expect(group.getByRole('radio')).toHaveCount(9);
    // Every original word is named exactly once inside its quadrant, independently of colour.
    for (const word of family.words) {
      await expect(group.getByRole('radio', { name: word, exact: true })).toHaveCount(1);
    }
  }
  const anxious = cloud.getByRole('radio', { name: 'Anxious', exact: true });
  await anxious.focus();
  await page.keyboard.press('Space');
  await expect(anxious).toBeChecked();
  await expect(page.getByText('Chosen:')).toContainText('Anxious');
});

test('browses emotions without saving and selects every bubble at its pointer centre', async ({ page }) => {
  const saved = entry(TODAY, 'morning', 'Fictional words for the geometric emotion cloud.', {
    mood: 3,
    energy: 2,
    emotion: 'calm',
    anotherEmotion: 'Fictional feeling in my own words.',
  });
  await seedJournal(page, { active: [saved] });
  const cloud = page.getByRole('group', { name: 'Emotion word cloud' });
  const anxious = cloud.getByRole('radio', { name: 'Anxious', exact: true });
  await anxious.hover();
  await expect(anxious).toHaveAccessibleDescription('Uneasy about something that might happen.');
  await expect(page.getByText('Anxious:', { exact: true })).toBeVisible();
  await anxious.focus();
  await expect(anxious).toBeFocused();
  await expect(anxious).not.toBeChecked();
  await expect(cloud.getByRole('radio', { name: 'Calm', exact: true })).toBeChecked();
  await expect(cloud.getByRole('group', { name: 'Chosen emotion' })).toHaveText('Calm');
  await expect(page.getByRole('textbox', { name: 'Another emotion', exact: true })).toHaveValue(saved.anotherEmotion);
  // Give any unintended autosave enough time to run, without a wall-clock sleep.
  await page.clock.fastForward(2_000);
  expect(await savedEntries(page)).toEqual([saved]);

  for (const family of EMOTION_WORDS_BY_FAMILY) {
    for (const word of family.words) {
      const radio = cloud.getByRole('radio', { name: word, exact: true });
      await radio.scrollIntoViewIfNeeded();
      const box = await radio.boundingBox();
      expect(box, `${word}: a visible pointer target`).not.toBeNull();
      if (!box) throw new Error(`${word} has no pointer target.`);
      // Real coordinates expose an overlapping bubble or an obstructed centre.
      await page.mouse.click(box.x + box.width / 2, box.y + box.height / 2);
      await expect(radio, `${word}: its own centre selects it`).toBeChecked();
    }
  }
  await expect(saveStatus(page)).toHaveText('Saved', { timeout: 10_000 });
  expect(await savedEntries(page)).toEqual([
    expect.objectContaining({ mood: 3, energy: 2, emotion: 'at-ease', anotherEmotion: saved.anotherEmotion }),
  ]);
  await page.reload();
  await expect(page.getByRole('radio', { name: 'At Ease', exact: true })).toBeChecked();
  await expect(page.getByRole('group', { name: 'Mood', exact: true }).getByRole('radio', { name: /^3,/ })).toBeChecked();
  await expect(page.getByRole('group', { name: 'How is my energy?', exact: true }).getByRole('radio', { name: /^2,/ })).toBeChecked();
  await expect(page.getByRole('textbox', { name: 'Another emotion', exact: true })).toHaveValue(saved.anotherEmotion);
});

test('keeps an entry that can no longer be saved open, with its reload offer, when another view is chosen', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('tab', { name: /^Evening/ }).click();
  const evening = journalPage(page, 'Evening');
  await evening.click();
  await page.keyboard.type('Fictional evening words.');
  await expect(saveStatus(page)).toHaveText('Saved', { timeout: 10_000 });

  // The saved entry changes elsewhere: its stored revision moves on, so the next save conflicts.
  await page.evaluate((key) => {
    const stored = JSON.parse(window.localStorage.getItem(key) ?? '{}');
    for (const item of stored.journal.entries) {
      if (item.entry.slot === 'evening') item.entry.revision += 1;
    }
    window.localStorage.setItem(key, JSON.stringify(stored));
  }, MEMORY_STORAGE_KEY);
  await page.keyboard.type(' More.');
  const failure = page.getByRole('alert');
  await expect(failure.getByRole('button', { name: 'Reload saved version' })).toBeVisible({ timeout: 10_000 });

  await openView(page, 'Settings');
  await expect(page.getByText(/These changes can't be saved, so this entry stays open\./)).toBeVisible();
  await expect(page.getByRole('heading', { level: 1, name: 'Settings' })).toHaveCount(0);
  await expect(evening).toHaveText('Fictional evening words. More.');
  await expect(failure.getByRole('button', { name: 'Reload saved version' })).toBeVisible();

  await failure.getByRole('button', { name: 'Reload saved version' }).click();
  await expect(journalPage(page, 'Evening')).toHaveText('Fictional evening words.');
  await openView(page, 'Settings');
  await expect(page.getByRole('heading', { level: 1, name: 'Settings' })).toBeVisible();
});
