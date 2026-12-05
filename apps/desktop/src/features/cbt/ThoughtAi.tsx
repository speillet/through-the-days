import { useEffect, useRef, useState } from 'react';
import { toCommandError, useAiPort } from '../../api/client';
import type { CbtRequest, CbtResult, RetainedCbtPrompt } from '../../api/cbt-types';
import type { AiStatus } from '../../api/types';
import { Button } from '../../components/Button';
import { Dialog } from '../../components/Dialog';
import { CBT_STEPS } from '../../domain/cbt';
import { newId } from '../../domain/entry';
import { useNavigation } from '../../state/navigation';
import { CbtSupport } from './Support';

export function ThoughtAi({ reflectionId, step, text, retained, retain }: { reflectionId: string; step: number; text: string; retained: RetainedCbtPrompt[]; retain(prompt: RetainedCbtPrompt): void }) {
  const api = useAiPort();
  const { navigate } = useNavigation();
  const [status, setStatus] = useState<AiStatus | null>(null);
  const [preview, setPreview] = useState<CbtRequest | null>(null);
  const [result, setResult] = useState<CbtResult | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const serial = useRef(0);
  const activeRequest = useRef(false);
  const seen = useRef(new Set<string>());
  const inputKey = JSON.stringify([step, text]);
  const tooLong = new TextEncoder().encode(text).length > 24_000;
  const repeated = seen.current.has(inputKey);
  useEffect(() => { let active = true; void api.openaiStatus().then((next) => { if (active) setStatus(next); }, (caught) => { if (active) setError(toCommandError(caught).message); }); return () => { active = false; }; }, [api]);
  useEffect(() => {
    setPreview(null); setResult(null); setError(null); setBusy(false);
    return () => { serial.current++; if (activeRequest.current) { activeRequest.current = false; void api.cancelOpenaiRequest().catch(() => {}); } };
  }, [api, step, text]);
  async function send() {
    if (!preview || busy || seen.current.has(inputKey)) return;
    const request = preview;
    const run = ++serial.current;
    activeRequest.current = true;
    setPreview(null); setBusy(true); setError(null);
    try {
      const answer = await api.requestCbtSuggestions(request);
      if (run !== serial.current) return;
      seen.current.add(inputKey); setResult(answer);
    } catch (caught) { if (run === serial.current) { const error = toCommandError(caught); if (error.code === 'aiRepeated') seen.current.add(inputKey); else setError(error.message); } }
    finally { if (run === serial.current) { activeRequest.current = false; setBusy(false); } }
  }
  function cancel() { serial.current++; activeRequest.current = false; setBusy(false); void api.cancelOpenaiRequest().catch((caught) => setError(toCommandError(caught).message)); }
  return <aside className="cbt-ai" aria-label="Optional AI reflection">
    <h3>Another way to look at this</h3>
    <p className="reading-meta">Optional AI-selected reflection prompts. Your answer stays yours; no change is made automatically.</p>
    {status?.ready && status.selectedModel ? <Button disabled={busy || !text.trim() || repeated || tooLong} onClick={() => { setResult(null); setPreview({ model: status.selectedModel!, reflectionId, step, text }); }}>Preview AI reflection</Button> : <Button variant="quiet" onClick={() => navigate('settings', { section: 'ai' })}>Connect OpenAI in Settings</Button>}
    {tooLong ? <p className="reading-meta">This answer is too long for this version’s AI reflection. You can continue manually; your complete answer stays saved.</p> : null}
    {busy ? <p role="status">Asking OpenAI… <Button variant="quiet" onClick={cancel}>Cancel AI request</Button></p> : null}
    {error ? <p role="alert">{error} Your answer is unchanged. You can continue manually.</p> : null}
    {result?.support ? <CbtSupport urgent /> : result ? <div>
      <p className="reading-meta">AI-selected prompts · OpenAI · {result.model}</p>
      {result.suggestions.length ? result.suggestions.map((suggestion) => {
        const saved = retained.some((prompt) => prompt.step === step && prompt.sourceQuote === suggestion.sourceQuote && prompt.model === result.model && prompt.text === suggestion.text);
        return <div className="cbt-suggestion" key={suggestion.kind}>
          <blockquote className="cbt-preserve">{suggestion.sourceQuote}</blockquote><p>{suggestion.text}</p>
          <Button disabled={saved || retained.length >= 32} onClick={() => retain({ id: newId(), step, text: suggestion.text, sourceQuote: suggestion.sourceQuote, model: result.model, promptVersion: result.promptVersion, savedAt: 0 })}>{saved ? 'Prompt saved separately' : 'Save this AI prompt'}</Button>
        </div>;
      }) : <p>No further prompt was suggested. You can continue or pause.</p>}
      <Button variant="quiet" onClick={() => setResult(null)}>Dismiss AI prompts</Button>
    </div> : null}
    {repeated ? <p className="reading-meta">There is no new information in this answer. You can pause, plan a small action or return to your journal using the controls above.</p> : null}
    <Dialog open={preview !== null} title="Send this answer to OpenAI?" onClose={() => setPreview(null)}
      description="Only the answer and stage shown here will leave this Mac, with the app’s reflection instructions. OpenAI processes the request under its own policies and bills your account. Nothing else from your journal is included."
      footer={<><Button onClick={() => setPreview(null)}>Cancel</Button><Button variant="primary" onClick={() => void send()}>Send this answer</Button></>}>
      {preview ? <><p>Provider: OpenAI<br />Model: {preview.model}<br />Stage: {preview.step + 1} · {CBT_STEPS[preview.step].label}<br />Length: {Array.from(preview.text).length} characters</p><pre className="cbt-preserve">{preview.text}</pre><p>Suggestions are temporary unless you explicitly save one. Responses are requested with provider storage disabled.</p></> : null}
    </Dialog>
  </aside>;
}
