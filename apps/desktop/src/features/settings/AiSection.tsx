// AI assistance: off until the person saves a key for a provider (D-018). The key is typed
// once into a password field and goes to macOS Keychain through native code; the interface
// never receives it back, only whether a key is saved and how the provider answered the check.
// Only models available to the key that passed the app's correction checks are offered, with
// Claude Opus 5.5 preselected. SettingsView renders the section frame and its h2.

import { useState, type FormEvent } from 'react';
import { toCommandError, useAiPort } from '../../api/client';
import type { AiStatus, KeyCheck } from '../../api/types';
import { Button } from '../../components/Button';
import { Notice, type NoticeTone } from '../../components/Notice';
import { RadioGroup } from '../../components/RadioGroup';
import { TextField } from '../../components/TextField';
import { DEFAULT_AI_MODEL } from '../../domain/ai';
import { OpenAiSection, OpenRouterSection } from './OpenAiSection';
import { useAi } from '../../state/ai';
import '../backup/backup.css';

type Busy = 'save' | 'check' | 'remove' | 'model' | null;

interface Feedback {
  tone: NoticeTone;
  text: string;
}

const CHECK_TEXT: Readonly<Record<KeyCheck, string>> = {
  notChecked: 'The key will be checked with Claude before the first request.',
  accepted: 'Claude accepted the key.',
  rejected: 'Claude did not accept this key. Check it in your Anthropic account, then replace it.',
  unreachable:
    'The key could not be checked yet because Claude could not be reached. It will be checked again before the first request.',
};

/** What a finished check means for the person, shown once after saving or checking again. */
function checkedFeedback(status: AiStatus): Feedback {
  if (status.check === 'rejected') return { tone: 'error', text: CHECK_TEXT.rejected };
  if (status.check === 'unreachable') return { tone: 'warning', text: CHECK_TEXT.unreachable };
  if (status.check === 'notChecked') return { tone: 'info', text: 'The check was cancelled.' };
  return { tone: 'success', text: 'Key saved. Claude accepted it.' };
}

export function AiSection() {
  return (
    <div className="settings-stack ai-settings">
      <p className="settings-text">
        AI assistance is optional and off until you save an API key. Writing, reading and backups never depend on it.
      </p>
      <ul className="settings-list">
        <li>Requests go from this Mac to the provider you connect, and are billed to your own provider account.</li>
        <li>
          The key is kept only in macOS Keychain on this Mac. The app never shows it again and never saves it in the
          journal, backups or logs.
        </li>
        <li>
          Saving a key sends one check to the provider, with no journal content. Nothing from your journal is sent
          without a preview of exactly what will be sent and your consent for that request.
        </li>
      </ul>

      <ClaudeSettings />
      <OpenAiSection />
      <OpenRouterSection />
    </div>
  );
}

function ClaudeSettings() {
  const api = useAiPort();
  const { status, setStatus } = useAi();
  const [busy, setBusy] = useState<Busy>(null);
  const [replacing, setReplacing] = useState(false);
  const [key, setKey] = useState('');
  const [keyError, setKeyError] = useState<string | null>(null);
  const [feedback, setFeedback] = useState<Feedback | null>(null);

  async function run(kind: Exclude<Busy, null>, work: () => Promise<void>) {
    if (busy) return;
    setBusy(kind);
    setFeedback(null);
    try {
      await work();
    } catch (caught) {
      const error = toCommandError(caught);
      if (error.code === 'aiKeyFormat') setKeyError(error.message);
      else setFeedback({ tone: 'error', text: error.message });
    } finally {
      setBusy(null);
    }
  }

  function saveKey(event: FormEvent) {
    event.preventDefault();
    setKeyError(null);
    if (key.trim() === '') {
      setKeyError('Paste your Claude API key.');
      return;
    }
    void run('save', async () => {
      const next = await api.saveAiKey(key);
      setKey('');
      setReplacing(false);
      setStatus(next);
      setFeedback(checkedFeedback(next));
    });
  }

  const checkAgain = () =>
    run('check', async () => {
      const next = await api.checkAiKey();
      setStatus(next);
      setFeedback(checkedFeedback(next));
    });

  const removeKey = () =>
    run('remove', async () => {
      const next = await api.removeAiKey();
      setStatus(next);
      setReplacing(false);
      setFeedback({
        tone: 'success',
        text: 'The key was removed from macOS Keychain. Claude assistance is off; your journal is unchanged.',
      });
    });

  const chooseModel = (model: string) =>
    run('model', async () => {
      setStatus(await api.selectAiModel(model));
    });

  if (!status) {
    return (
      <p className="settings-text" role="status">
        Reading Claude settings…
      </p>
    );
  }

  const checking = busy === 'save' || busy === 'check';
  const showForm = !status.keySaved || replacing;
  const selectedName = status.models.find((model) => model.id === status.selectedModel)?.name ?? status.selectedModel;

  return (
    <>
      <div className="backup-group">
        <h3 className="backup-group__title">Provider</h3>
        <dl className="backup-facts">
          <dt>Provider</dt>
          <dd>Claude, by Anthropic</dd>
          <dt>API key</dt>
          <dd>{status.keySaved ? 'Key saved' : 'No key saved'}</dd>
          {status.keySaved ? (
            <>
              <dt>Key check</dt>
              <dd>{CHECK_TEXT[status.check]}</dd>
            </>
          ) : null}
          {status.ready && selectedName ? (
            <>
              <dt>Model</dt>
              <dd>{selectedName}</dd>
            </>
          ) : null}
        </dl>

        {showForm ? (
          <form className="settings-stack" onSubmit={saveKey} noValidate>
            <TextField
              label={replacing ? 'New Claude API key' : 'Claude API key'}
              hint="Paste a key from your Anthropic account. It is checked once with Claude, without journal content."
              type="password"
              autoComplete="off"
              spellCheck={false}
              value={key}
              error={keyError}
              onChange={(event) => {
                setKey(event.target.value);
                setKeyError(null);
              }}
            />
            <div className="settings-actions">
              <Button type="submit" variant="primary" busy={busy === 'save'}>
                {busy === 'save' ? 'Checking…' : 'Save key'}
              </Button>
              {replacing ? (
                <Button
                  variant="quiet"
                  disabled={busy !== null}
                  onClick={() => {
                    setReplacing(false);
                    setKey('');
                    setKeyError(null);
                  }}
                >
                  Cancel
                </Button>
              ) : null}
            </div>
          </form>
        ) : (
          <div className="settings-actions">
            <Button disabled={busy !== null} onClick={() => setReplacing(true)}>
              Replace key…
            </Button>
            {status.check !== 'accepted' ? (
              <Button busy={busy === 'check'} disabled={busy !== null && busy !== 'check'} onClick={() => void checkAgain()}>
                {busy === 'check' ? 'Checking…' : 'Check again'}
              </Button>
            ) : null}
            <Button variant="quiet" busy={busy === 'remove'} disabled={checking} onClick={() => void removeKey()}>
              Remove key
            </Button>
          </div>
        )}

        {checking ? (
          <div className="settings-actions" role="status">
            <span className="settings-text">Checking the key with Claude…</span>
            <Button variant="quiet" size="small" onClick={() => void api.cancelAiRequest()}>
              Cancel check
            </Button>
          </div>
        ) : null}
        {feedback ? <Notice tone={feedback.tone}>{feedback.text}</Notice> : null}
      </div>

      {status.keySaved && status.check !== 'rejected' ? (
        <div className="backup-group">
          <h3 className="backup-group__title">Model</h3>
          {status.modelUnavailable ? (
            <Notice tone="warning">
              The model you chose, {status.selectedModel}, is no longer available to this key or no longer passes the
              app’s checks. Choose another model; nothing is sent until you do.
            </Notice>
          ) : null}
          {status.models.length > 0 ? (
            <RadioGroup
              legend="Model"
              legendHidden
              hint="Only models that passed the app’s correction checks are listed."
              value={status.modelUnavailable ? null : status.selectedModel}
              options={status.models.map((model) => ({
                value: model.id,
                label: model.name,
                description: model.id === DEFAULT_AI_MODEL ? 'Default' : undefined,
              }))}
              disabled={busy !== null}
              onChange={(model) => void chooseModel(model)}
            />
          ) : status.check === 'accepted' ? (
            <p className="settings-note">
              None of the models available to this key has passed the app’s correction checks yet, so Claude corrections stay off.
            </p>
          ) : (
            <p className="settings-note">Models are listed once Claude has accepted the key.</p>
          )}
        </div>
      ) : null}
    </>
  );
}
