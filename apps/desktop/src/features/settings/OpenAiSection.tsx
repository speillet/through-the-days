import { useEffect, useState } from 'react';
import { toCommandError, useAiPort } from '../../api/client';
import type { AiStatus } from '../../api/types';
import { Button } from '../../components/Button';
import { TextField } from '../../components/TextField';

export function OpenAiSection() {
  const api = useAiPort();
  const [status, setStatus] = useState<AiStatus | null>(null);
  const [key, setKey] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => { let active = true; void api.openaiStatus().then((value) => { if (active) setStatus(value); }, (error) => { if (active) setError(toCommandError(error).message); }); return () => { active = false; }; }, [api]);
  async function run(work: () => Promise<AiStatus>) {
    setBusy(true); setError(null);
    try { setStatus(await work()); } catch (caught) { setError(toCommandError(caught).message); }
    finally { setKey(''); setBusy(false); }
  }
  return <div className="backup-group settings-stack">
    <h3>OpenAI · CBT and ACT assistance</h3>
    <p className="settings-text">OpenAI can suggest prompts for one CBT worksheet answer, or explore selected journal text with CBT, ACT or Both. Before every send, preview the exact answer or selected fields, the requested approach, provider and model, then choose whether to send.</p>
    <p className="settings-text">The manual exercises work offline. Requests are billed to your OpenAI account.</p>
    <p className="settings-text">Keys are kept in macOS Keychain, outside journals, backups and logs. Checking the key lists models without sending journal content.</p>
    <p className="settings-text">Worksheet prompts, CBT journal analysis and ACT/Both journal analysis each need their own passing model checks. Claude writing corrections have a separate connection and checks. Passing one set does not enable the others; these checks do not establish clinical effectiveness.</p>
    {status ? <>
      <p role="status">{status.keySaved ? `Key saved · ${status.check === 'accepted' ? 'OpenAI accepted the key' : status.check === 'rejected' ? 'OpenAI rejected the key' : status.check === 'unreachable' ? 'OpenAI could not be reached' : 'Not checked'}` : 'No OpenAI key saved'}</p>
      <form className="settings-stack" onSubmit={(event) => { event.preventDefault(); const submitted = key; setKey(''); void run(() => api.saveOpenaiKey(submitted)); }}>
        <TextField type="password" label={status.keySaved ? 'Replace OpenAI API key' : 'OpenAI API key'} autoComplete="off" spellCheck={false} value={key} onChange={(event) => setKey(event.target.value)} />
        <div className="settings-actions">
          <Button type="submit" disabled={busy || !key.trim()}>Save OpenAI key</Button>
          {status.keySaved ? <><Button disabled={busy} onClick={() => void run(() => api.checkOpenaiKey())}>Check OpenAI key</Button><Button disabled={busy} variant="quiet" onClick={() => void run(() => api.removeOpenaiKey())}>Remove OpenAI key</Button></> : null}
        </div>
      </form>
      {status.models.length ? <label className="reading-field">OpenAI model<select disabled={busy} value={status.selectedModel ?? ''} onChange={(event) => void run(() => api.selectOpenaiModel(event.target.value))}>
        <option value="" disabled>Choose a tested model</option>{status.models.map((model) => <option key={model.id} value={model.id}>{model.name} · {model.id}</option>)}
      </select></label> : status.keySaved && status.check === 'accepted' ? <p>No available model has passed the worksheet-prompt checks. Manual exercises remain available.</p> : null}
      {status.modelUnavailable ? <p role="alert">The selected model is unavailable. Choose a tested model before sending.</p> : null}
    </> : <p>Reading OpenAI settings…</p>}
    {busy ? <div role="status">Checking OpenAI… <Button variant="quiet" onClick={() => void api.cancelOpenaiRequest().catch((error) => setError(toCommandError(error).message))}>Cancel OpenAI check</Button></div> : null}
    {error ? <p role="alert">{error}</p> : null}
  </div>;
}
