import { screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { describe, expect, it } from 'vitest';
import { createMemoryStorage } from '../../api/memory';
import type { MemoryApiOptions } from '../../api/memory';
import { createTestApi, renderWithProviders } from '../../test/render';
import { AiSection } from './AiSection';

const KEY = 'synthetic-test-key-0001';
const REJECTED_KEY = 'synthetic-rejected-key-0002';

async function renderAi(options: MemoryApiOptions = {}) {
  const api = createTestApi(options);
  const rendered = renderWithProviders(<AiSection />, { api, initialView: 'settings' });
  await screen.findByRole('heading', { level: 3, name: 'Provider' });
  return { ...rendered, api };
}

async function saveKey(user: ReturnType<typeof userEvent.setup>, key = KEY) {
  await user.type(screen.getByLabelText(/Claude API key/), key);
  await user.click(screen.getByRole('button', { name: 'Save key' }));
}

describe('AI assistance settings', () => {
  it('can manage an OpenRouter key while no correction model is eligible', async () => {
    const user = userEvent.setup();
    const { api } = await renderAi({ ai: { openrouterCorrectionModels: [] } });
    const field = await screen.findByLabelText('OpenRouter API key');
    expect(field).toHaveAttribute('type', 'password');
    await user.type(field, REJECTED_KEY);
    await user.click(screen.getByRole('button', { name: 'Save OpenRouter key' }));
    expect(await screen.findByText(/OpenRouter rejected the key/)).toBeVisible();
    await user.type(screen.getByLabelText('Replace OpenRouter API key'), KEY);
    await user.click(screen.getByRole('button', { name: 'Save OpenRouter key' }));
    expect(await screen.findByText(/No available OpenRouter model has passed/)).toBeVisible();
    expect(screen.getByLabelText('Replace OpenRouter API key')).toHaveValue('');
    expect(screen.queryByLabelText('OpenRouter correction model')).not.toBeInTheDocument();
    await expect(api.openrouterStatus()).resolves.toMatchObject({ keySaved: true, ready: false });
    await expect(api.openaiStatus()).resolves.toMatchObject({ keySaved: false });
    await user.click(screen.getByRole('button', { name: 'Remove OpenRouter key' }));
    expect(await screen.findByText('No OpenRouter key saved')).toBeVisible();
  });

  it('is off until a key is saved, and never sends anything on its own', async () => {
    const { api } = await renderAi();
    const text = document.body.textContent ?? '';
    expect(text).toContain('AI assistance is optional and off until you save an API key.');
    expect(text).toContain('Claude, by Anthropic');
    expect(text).toContain('No key saved');
    expect(screen.getByLabelText('Claude API key')).toHaveAttribute('type', 'password');
    expect(screen.queryByRole('heading', { level: 3, name: 'Model' })).not.toBeInTheDocument();
    await expect(api.aiStatus()).resolves.toMatchObject({ keySaved: false, ready: false });
  });

  it('saves a key without showing it again, checks it, and preselects Claude Opus 5.5 among tested models', async () => {
    const user = userEvent.setup();
    const { api } = await renderAi();
    await saveKey(user);

    expect(await screen.findByText('Key saved. Claude accepted it.')).toBeInTheDocument();
    expect(screen.getByText('Key saved')).toBeInTheDocument();
    expect(screen.queryByLabelText(/Claude API key/)).not.toBeInTheDocument();
    // The interface never holds the key once it is saved.
    expect(document.body.innerHTML).not.toContain(KEY);
    const models = screen.getByRole('group', { name: 'Model' });
    expect(within(models).getByRole('radio', { name: /Claude Opus 5\.5/ })).toBeChecked();
    expect(within(models).getByRole('radio', { name: /Claude Sonnet 5\.5/ })).not.toBeChecked();
    // Available to the key, but not tested: not offered.
    expect(within(models).queryByRole('radio', { name: /Haiku/ })).not.toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Replace key…' })).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Remove key' })).toBeInTheDocument();

    await user.click(within(models).getByRole('radio', { name: /Claude Sonnet 5\.5/ }));
    await expect(api.aiStatus()).resolves.toMatchObject({ selectedModel: 'claude-sonnet-5-5', ready: true });
    expect(within(models).getByRole('radio', { name: /Claude Sonnet 5\.5/ })).toBeChecked();
  });

  it('keeps AI off when Claude does not accept the key', async () => {
    const user = userEvent.setup();
    const { api } = await renderAi();
    await saveKey(user, REJECTED_KEY);
    expect(await screen.findByRole('alert')).toHaveTextContent(
      'Claude did not accept this key. Check it in your Anthropic account, then replace it.',
    );
    expect(screen.queryByRole('heading', { level: 3, name: 'Model' })).not.toBeInTheDocument();
    await expect(api.aiStatus()).resolves.toMatchObject({ keySaved: true, check: 'rejected', ready: false });
    expect(screen.getByRole('button', { name: 'Check again' })).toBeInTheDocument();
  });

  it('says the key could not be checked yet when Claude cannot be reached, and checks again on request', async () => {
    const user = userEvent.setup();
    let reachable = false;
    const { api } = await renderAi({ ai: { reachable: () => reachable } });
    await saveKey(user);
    expect(
      await screen.findByText(
        'The key could not be checked yet because Claude could not be reached. It will be checked again before the first request.',
        { selector: '.notice *' },
      ),
    ).toBeInTheDocument();
    expect(screen.getByText('Models are listed once Claude has accepted the key.')).toBeInTheDocument();
    await expect(api.aiStatus()).resolves.toMatchObject({ check: 'unreachable', ready: false });

    reachable = true;
    await user.click(screen.getByRole('button', { name: 'Check again' }));
    expect(await screen.findByText('Key saved. Claude accepted it.')).toBeInTheDocument();
    expect(screen.getByRole('radio', { name: /Claude Opus 5\.5/ })).toBeChecked();
  });

  it('offers no model until one has passed the correction checks', async () => {
    const user = userEvent.setup();
    const { api } = await renderAi({ ai: { testedModels: [] } });
    await saveKey(user);
    expect(
      await screen.findByText(
        'None of the models available to this key has passed the app’s correction checks yet, so Claude corrections stay off.',
      ),
    ).toBeInTheDocument();
    expect(screen.queryByRole('radio')).not.toBeInTheDocument();
    await expect(api.aiStatus()).resolves.toMatchObject({ check: 'accepted', models: [], ready: false });
  });

  it('asks to choose again when the chosen model is no longer available', async () => {
    const user = userEvent.setup();
    const storage = createMemoryStorage();
    await createTestApi({ storage }).saveAiKey(KEY);
    const { api } = await renderAi({ storage, ai: { availableModels: ['claude-sonnet-5-5', 'claude-haiku-5-5'] } });
    expect(screen.getByRole('radio', { name: /Claude Opus 5\.5/ })).toBeChecked();
    await user.click(screen.getByRole('button', { name: 'Replace key…' }));
    await saveKey(user);

    expect(await screen.findByText(/The model you chose, claude-opus-5-5, is no longer available/)).toBeInTheDocument();
    expect(screen.getByRole('radio', { name: /Claude Sonnet 5\.5/ })).not.toBeChecked();
    await expect(api.aiStatus()).resolves.toMatchObject({ modelUnavailable: true, ready: false });
    await user.click(screen.getByRole('radio', { name: /Claude Sonnet 5\.5/ }));
    await expect(api.aiStatus()).resolves.toMatchObject({ modelUnavailable: false, ready: true });
    expect(screen.queryByText(/is no longer available/)).not.toBeInTheDocument();
  });

  it('replaces and removes the key', async () => {
    const user = userEvent.setup();
    const { api } = await renderAi();
    await saveKey(user);
    await screen.findByText('Key saved. Claude accepted it.');

    await user.click(screen.getByRole('button', { name: 'Replace key…' }));
    expect(screen.getByLabelText('New Claude API key')).toHaveValue('');
    await user.click(screen.getByRole('button', { name: 'Cancel' }));
    expect(screen.queryByLabelText('New Claude API key')).not.toBeInTheDocument();

    await user.click(screen.getByRole('button', { name: 'Remove key' }));
    expect(
      await screen.findByText(
        'The key was removed from macOS Keychain. Claude assistance is off; your journal is unchanged.',
      ),
    ).toBeInTheDocument();
    expect(screen.getByText('No key saved')).toBeInTheDocument();
    expect(screen.getByLabelText('Claude API key')).toBeInTheDocument();
    await expect(api.aiStatus()).resolves.toMatchObject({ keySaved: false, ready: false, selectedModel: null });
  });

  it('explains a malformed key next to the field', async () => {
    const user = userEvent.setup();
    const { api } = await renderAi();
    await user.click(screen.getByRole('button', { name: 'Save key' }));
    expect(screen.getByLabelText('Claude API key')).toHaveAccessibleDescription(/Paste your Claude API key\./);
    await saveKey(user, 'two words');
    expect(screen.getByLabelText('Claude API key')).toHaveAccessibleDescription(
      /Paste the whole API key, without spaces or line breaks\./,
    );
    await expect(api.aiStatus()).resolves.toMatchObject({ keySaved: false });
  });
});
