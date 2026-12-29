import { screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { describe, expect, it } from 'vitest';
import { createTestApi, renderWithProviders } from '../../test/render';
import { PrivacySection } from './PrivacySection';

describe('Privacy information', () => {
  it('states how the live journal is protected and how that differs from encrypted backups', async () => {
    const api = createTestApi({
      startup: { dataLocation: '/Users/fictional/Library/Application Support/com.throughthedays.app' },
    });
    renderWithProviders(<PrivacySection />, { api, initialView: 'settings' });
    await screen.findByRole('heading', { level: 3, name: 'Your journal on this Mac' });
    const text = document.body.textContent ?? '';

    expect(text).toContain('/Users/fictional/Library/Application Support/com.throughthedays.app');
    expect(text).toContain('protected by your macOS account and by the Mac’s disk protections');
    expect(text).toContain('The app does not encrypt this live journal itself');
    expect(text).toContain('it cannot tell whether FileVault disk encryption is turned on');
    expect(text).toContain('Backups are separate copies of the journal, encrypted with your backup passphrase.');
    expect(text).toContain('The app never uploads your backups.');
    expect(text).toContain('Deleted entries, CBT thought records, ACT reflections, action plans and practice paths stay in their respective trash for 30 days.');
    expect(text).toContain('the 30 most recent backups are kept, whatever their dates');
    expect(text).toContain('Deleting is not forensic erasure');
    expect(text).toContain('AI assistance is off unless you save an API key for a provider.');
    expect(text).toContain('never the key or your writing');
    expect(text).toContain(
      'Time Machine and other backups of this Mac keep their own copies of your journal, unencrypted unless the backup disk is encrypted.',
    );
    expect(text).toContain('Deleting records or erasing app data doesn’t remove those copies');
    expect(text).toContain('a service such as iCloud Drive keeps when it syncs your backup folder');
    // Never an encryption or FileVault claim the app cannot keep.
    expect(text).not.toMatch(/journal is encrypted|FileVault is (?:on|enabled)|vault password/i);
  });

  it('distinguishes each consent boundary, temporary replies and explicitly retained AI material', async () => {
    renderWithProviders(<PrivacySection />, { api: createTestApi(), initialView: 'settings' });
    const heading = await screen.findByRole('heading', { name: 'Optional AI assistance' });
    const block = within(heading.parentElement!);
    expect(block.getByText(/For corrections, your chosen provider \(Claude, OpenAI or OpenRouter\) receives one writing field/)).toBeVisible();
    expect(block.getByText(/OpenRouter forwards that field to the model provider named in the preview/)).toBeVisible();
    expect(block.getByText(/OpenAI receives only the current CBT answer and stage for worksheet prompts/)).toBeVisible();
    expect(block.getByText(/selected saved text fields and their displayed date, Morning\/Evening slot and field labels/)).toBeVisible();
    expect(block.getByText(/Each send has a fresh preview naming the provider and model/)).toHaveTextContent('Nothing is sent until you agree.');
    expect(block.getByText(/each need their own passing model checks/)).toHaveTextContent('do not establish clinical effectiveness');
    expect(block.getByText(/Accepted corrections are saved as your own writing/)).toHaveTextContent('without an AI mark');
    expect(block.getByText(/Worksheet and practice replies stay temporary unless you explicitly save/)).toHaveTextContent('included in encrypted backups');
    expect(screen.getByText(/Ask My Journal sends only the question and selected dated passages/)).toHaveTextContent('without the question, search words, raw reply or copied quotations');
    expect(block.getByText(/Saved worksheet prompts remain in correction history/)).toHaveTextContent('until the worksheet is permanently deleted');
    expect(block.getByText(/Clear saved AI material removes generated path content/)).toHaveTextContent('keeping your authored targets, notes and exercise answers');
    expect(block.getByText(/Earlier backups can still contain that material/)).toBeVisible();
    expect(block.getByText(/These records stay outside the journal/)).toHaveTextContent('not backed up or restored');
    expect(document.body).not.toHaveTextContent('The only exception is writing you choose to send for corrections');
  });

  it('keeps authored records when clearing local summaries and says earlier backups still contain them', async () => {
    const user = userEvent.setup();
    const api = createTestApi();
    await api.saveWeeklyNotes('2026-11-22', 'Fictional weekly notes to keep.', 0);
    expect((await api.generateWeeklySummary('2026-11-22')).summary).not.toBeNull();
    const milestone = await api.saveMilestone({
      id: '00000000-0000-4000-8000-000000000024',
      date: '2026-11-21',
      title: 'Fictional milestone to keep',
      notes: '',
      revision: 0,
    });
    renderWithProviders(<PrivacySection />, { api, initialView: 'settings' });
    await screen.findByRole('heading', { level: 3, name: 'Generated reading information' });
    const text = document.body.textContent ?? '';
    expect(text).toContain('Your original writing, weekly notes and private milestones are kept.');
    expect(text).toContain(
      'Backups made before you clear summaries still contain them until those backups are removed.',
    );

    await user.click(screen.getByRole('button', { name: 'Clear local summaries' }));
    expect(await screen.findByRole('status')).toHaveTextContent('Local summaries cleared.');
    await expect(api.weeklyReview('2026-11-22')).resolves.toMatchObject({
      notes: 'Fictional weekly notes to keep.',
      summary: null,
    });
    await expect(api.listMilestones()).resolves.toEqual([milestone]);
  });
});
