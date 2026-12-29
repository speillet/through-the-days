import { useEffect, useState } from 'react';
import { toCommandError, useAiPort } from '../../api/client';
import type { AiStatus } from '../../api/types';
import { useAi } from '../../state/ai';
import { ConnectionControls } from './ConnectionControls';

export function OpenAiSection() {
  const api = useAiPort();
  const { openaiCorrections, refreshOpenaiCorrections } = useAi();
  const [worksheet, setWorksheet] = useState<AiStatus | null>(null);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    let active = true;
    void api.openaiStatus().then(
      (value) => { if (active) setWorksheet(value); },
      (error) => { if (active) setError(toCommandError(error).message); },
    );
    return () => { active = false; };
  }, [api]);
  return (
    <div className="backup-group settings-stack">
      <h3>OpenAI · Corrections, CBT and ACT assistance</h3>
      <p className="settings-text">
        Writing corrections use the same OpenAI key and a separately tested model. Each request sends one
        field you preview and approve.
      </p>
      <p className="settings-text">
        OpenAI can suggest prompts for one CBT worksheet answer, or explore selected journal text with CBT,
        ACT or Both. Before every send, preview the exact answer or selected fields, the requested approach,
        provider and model, then choose whether to send.
      </p>
      <p className="settings-text">
        The manual exercises work offline. Requests are billed to your OpenAI account.
      </p>
      <p className="settings-text">
        Keys are kept in macOS Keychain, outside journals, backups and logs. Checking the key lists models
        without sending journal content.
      </p>
      <p className="settings-text">
        Worksheet prompts, CBT journal analysis and ACT/Both journal analysis each need their own passing
        model checks. Claude writing corrections have a separate connection and checks. Passing one set does
        not enable the others; these checks do not establish clinical effectiveness.
      </p>
      {error ? <p role="alert">{error}</p> : null}
      <ConnectionControls
        name="OpenAI"
        connection={worksheet}
        corrections={openaiCorrections}
        save={api.saveOpenaiKey}
        check={api.checkOpenaiKey}
        remove={api.removeOpenaiKey}
        cancel={api.cancelOpenaiRequest}
        select={api.selectOpenaiCorrectionModel}
        refresh={refreshOpenaiCorrections}
        onWorksheetChange={setWorksheet}
        selectWorksheet={api.selectOpenaiModel}
      />
    </div>
  );
}

export function OpenRouterSection() {
  const api = useAiPort();
  const { openrouter, refreshOpenrouter } = useAi();
  return (
    <div className="backup-group settings-stack">
      <h3>OpenRouter · Writing corrections</h3>
      <p className="settings-text">
        OpenRouter forwards the field you approve to the model provider shown in the preview.
        Each request is billed to your OpenRouter account. The app asks for zero data retention
        and never retries with a different provider or model.
      </p>
      <p className="settings-text">
        Your separate OpenRouter key stays in macOS Keychain. Checking it sends no journal content.
      </p>
      <ConnectionControls
        name="OpenRouter"
        connection={openrouter}
        corrections={openrouter}
        save={api.saveOpenrouterKey}
        check={api.checkOpenrouterKey}
        remove={api.removeOpenrouterKey}
        cancel={api.cancelOpenrouterRequest}
        select={api.selectOpenrouterModel}
        refresh={refreshOpenrouter}
      />
    </div>
  );
}
