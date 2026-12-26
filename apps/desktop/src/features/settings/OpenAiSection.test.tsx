import { screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryStorage } from '../../api/memory';
import { describe, expect, it, vi } from 'vitest';
import { createTestApi, renderWithProviders } from '../../test/render';
import { OpenAiSection } from './OpenAiSection';

describe('OpenAI assistance disclosures', () => {
  it('offers independently checked correction models without granting worksheet access or storing keys', async () => {
    const user = userEvent.setup();
    const storage = createMemoryStorage();
    const api = createTestApi({ storage });
    const send = vi.spyOn(api, 'requestOpenaiCorrections');
    renderWithProviders(<OpenAiSection />, { api, initialView: 'settings' });
    const key = 'synthetic-openai-key';
    await user.type(await screen.findByLabelText('OpenAI API key'), key);
    await user.click(screen.getByRole('button', { name: 'Save OpenAI key' }));
    const models = await screen.findByRole('combobox', { name: 'OpenAI correction model' });
    expect(models).toHaveValue('gpt-5.4-mini-2026-03-17');
    await user.selectOptions(models, 'synthetic-proofreader');
    expect(await createTestApi({ storage }).openaiCorrectionStatus()).toMatchObject({
      ready: true, selectedModel: 'synthetic-proofreader', provider: 'openai',
    });
    expect(await api.openaiStatus()).toMatchObject({ keySaved: true, ready: false });
    expect(await api.aiStatus()).toMatchObject({ keySaved: false });
    for (let i = 0; i < storage.length; i++) expect(storage.getItem(storage.key(i)!)).not.toContain(key);
    await user.click(screen.getByRole('button', { name: 'Remove OpenAI key' }));
    expect(await api.openaiCorrectionStatus()).toMatchObject({ keySaved: false, ready: false });
    expect(models).not.toBeInTheDocument();
    expect(send).not.toHaveBeenCalled();
  });
  it('describes the worksheet and selected-journal routes with separate gates, without sending content', async () => {
    const api = createTestApi();
    const worksheet = vi.spyOn(api, 'requestCbtSuggestions');
    const journal = vi.spyOn(api, 'sendCbtJournalAnalysis');
    renderWithProviders(<OpenAiSection />, { api, initialView: 'settings' });
    await screen.findByText('No OpenAI key saved');
    expect(screen.getByRole('heading', { name: 'OpenAI · Corrections, CBT and ACT assistance' })).toBeVisible();
    expect(screen.getByText(/Writing corrections use the same OpenAI key/)).toHaveTextContent('a separately tested model');
    expect(screen.getByText(/one CBT worksheet answer, or explore selected journal text with CBT, ACT or Both/)).toHaveTextContent('Before every send');
    expect(screen.getByText(/The manual exercises work offline/)).toHaveTextContent('billed to your OpenAI account');
    expect(screen.getByText(/Worksheet prompts, CBT journal analysis and ACT\/Both journal analysis each need their own passing model checks/)).toHaveTextContent('Claude writing corrections have a separate connection and checks');
    expect(screen.getByText(/Passing one set does not enable the others/)).toHaveTextContent('do not establish clinical effectiveness');
    expect(screen.getByText(/Keys are kept in macOS Keychain/)).toHaveTextContent('without sending journal content');
    expect(worksheet).not.toHaveBeenCalled();
    expect(journal).not.toHaveBeenCalled();
  });
});
