import { screen } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';
import { createTestApi, renderWithProviders } from '../../test/render';
import { OpenAiSection } from './OpenAiSection';

describe('OpenAI assistance disclosures', () => {
  it('describes the worksheet and selected-journal routes with separate gates, without sending content', async () => {
    const api = createTestApi();
    const worksheet = vi.spyOn(api, 'requestCbtSuggestions');
    const journal = vi.spyOn(api, 'sendCbtJournalAnalysis');
    renderWithProviders(<OpenAiSection />, { api, initialView: 'settings' });
    await screen.findByText('No OpenAI key saved');
    expect(screen.getByRole('heading', { name: 'OpenAI · CBT and ACT assistance' })).toBeVisible();
    expect(screen.getByText(/one CBT worksheet answer, or explore selected journal text with CBT, ACT or Both/)).toHaveTextContent('Before every send');
    expect(screen.getByText(/The manual exercises work offline/)).toHaveTextContent('billed to your OpenAI account');
    expect(screen.getByText(/Worksheet prompts, CBT journal analysis and ACT\/Both journal analysis each need their own passing model checks/)).toHaveTextContent('Claude writing corrections have a separate connection and checks');
    expect(screen.getByText(/Passing one set does not enable the others/)).toHaveTextContent('do not establish clinical effectiveness');
    expect(screen.getByText(/Keys are kept in macOS Keychain/)).toHaveTextContent('without sending journal content');
    expect(worksheet).not.toHaveBeenCalled();
    expect(journal).not.toHaveBeenCalled();
  });
});
