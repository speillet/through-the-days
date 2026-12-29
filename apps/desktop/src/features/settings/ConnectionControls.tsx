import { useState } from 'react';
import { toCommandError } from '../../api/client';
import type { AiStatus } from '../../api/types';
import { Button } from '../../components/Button';
import { TextField } from '../../components/TextField';
import { TAB_STOP } from '../../components/keyboard';

interface ConnectionProps {
  name: 'OpenAI' | 'OpenRouter';
  connection: AiStatus | null;
  corrections: AiStatus | null;
  save(key: string): Promise<AiStatus>;
  check(): Promise<AiStatus>;
  remove(): Promise<AiStatus>;
  cancel(): Promise<void>;
  select(model: string): Promise<AiStatus>;
  refresh(): Promise<void>;
  onWorksheetChange?(status: AiStatus): void;
  selectWorksheet?(model: string): Promise<AiStatus>;
}

export function ConnectionControls({
  name, connection, corrections, save, check, remove, cancel, select, refresh, onWorksheetChange, selectWorksheet,
}: ConnectionProps) {
  const worksheet = selectWorksheet ? connection : null;
  const [key, setKey] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  async function run(work: () => Promise<AiStatus>, correctionChoice = false) {
    setBusy(true);
    setError(null);
    try {
      const next = await work();
      if (!correctionChoice) onWorksheetChange?.(next);
    } catch (caught) {
      setError(toCommandError(caught).message);
    } finally {
      await refresh();
      setKey('');
      setBusy(false);
    }
  }

  if (!connection) return <p>Reading {name} settings…</p>;
  const checks = {
    accepted: name + ' accepted the key',
    rejected: name + ' rejected the key',
    unreachable: name + ' could not be reached',
    notChecked: 'Not checked',
  };
  return (
    <>
      <p role="status">
        {connection.keySaved ? 'Key saved · ' + checks[connection.check] : 'No ' + name + ' key saved'}
      </p>
      <form
        className="settings-stack"
        onSubmit={(event) => {
          event.preventDefault();
          const submitted = key;
          setKey('');
          void run(() => save(submitted));
        }}
      >
        <TextField
          type="password"
          label={connection.keySaved ? `Replace ${name} API key` : `${name} API key`}
          disabled={busy}
          autoComplete="off"
          spellCheck={false}
          value={key}
          onChange={(event) => setKey(event.target.value)}
        />
        <div className="settings-actions">
          <Button type="submit" disabled={busy || !key.trim()}>
            Save {name} key
          </Button>
          {connection.keySaved ? (
            <>
              <Button disabled={busy} onClick={() => void run(check)}>
                Check {name} key
              </Button>
              <Button
                disabled={busy}
                variant="quiet"
                onClick={() => void run(remove)}
              >
                Remove {name} key
              </Button>
            </>
          ) : null}
        </div>
      </form>
      {connection.keySaved && corrections?.keySaved && corrections.check !== 'rejected' ? (
        <>
          {corrections.modelUnavailable ? (
            <p role="alert">
              Your {name} correction model is unavailable. Choose a tested model to check your writing.
            </p>
          ) : null}
          {corrections.models.length ? (
            <label className="reading-field">
              {name} correction model
              <select
                tabIndex={TAB_STOP}
                disabled={busy}
                value={corrections.modelUnavailable ? '' : (corrections.selectedModel ?? '')}
                onChange={(event) => void run(() => select(event.target.value), true)}
              >
                <option value="" disabled>
                  Choose a tested model
                </option>
                {corrections.models.map((model) => (
                  <option key={model.id} value={model.id}>
                    {model.name === model.id ? model.id : `${model.name} · ${model.id}`}
                  </option>
                ))}
              </select>
            </label>
          ) : corrections.check === 'accepted' ? (
            <p>No available {name} model has passed the writing correction checks yet.</p>
          ) : null}
        </>
      ) : null}
      {worksheet && selectWorksheet ? (
        <>
          {worksheet.models.length ? (
            <label className="reading-field">
              OpenAI worksheet model
              <select
                tabIndex={TAB_STOP}
                disabled={busy}
                value={worksheet.modelUnavailable ? '' : (worksheet.selectedModel ?? '')}
                onChange={(event) => void run(() => selectWorksheet(event.target.value))}
              >
                <option value="" disabled>
                  Choose a tested model
                </option>
                {worksheet.models.map((model) => (
                  <option key={model.id} value={model.id}>
                    {model.name} · {model.id}
                  </option>
                ))}
              </select>
            </label>
          ) : worksheet.keySaved && worksheet.check === 'accepted' ? (
            <p>
              No available model has passed the worksheet-prompt checks. Manual exercises remain available.
            </p>
          ) : null}
          {worksheet.modelUnavailable ? (
            <p role="alert">The selected model is unavailable. Choose a tested model before sending.</p>
          ) : null}
        </>
      ) : null}
      {busy ? (
        <div role="status">
          Checking {name}…{' '}
          <Button
            variant="quiet"
            onClick={() => void cancel().catch((error) => setError(toCommandError(error).message))}
          >
            Cancel {name} check
          </Button>
        </div>
      ) : null}
      {error ? <p role="alert">{error}</p> : null}
    </>
  );
}
