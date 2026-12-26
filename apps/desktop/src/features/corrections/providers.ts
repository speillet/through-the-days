import type { AiAssistancePort, AiModel, AiProvider } from '../../api/types';
import type { AiContextValue } from '../../state/ai';

/** Snapshot all operations with the provider and model named in the preview. */
export interface CorrectionDestination {
  provider: AiProvider;
  name: string;
  account: string;
  model: AiModel;
  send: AiAssistancePort['requestCorrections'];
  finish: AiAssistancePort['finishCorrections'];
  cancel: AiAssistancePort['cancelAiRequest'];
  refresh(): Promise<void>;
}

export function correctionDestinations(
  api: AiAssistancePort,
  connections: AiContextValue,
): CorrectionDestination[] {
  const destinations: CorrectionDestination[] = [];
  for (const status of [connections.status, connections.openaiCorrections]) {
    if (!status?.ready) continue;
    const model = status.models.find((candidate) => candidate.id === status.selectedModel);
    if (!model) continue;
    const provider = status.provider;
    if (provider === 'claude') {
      destinations.push({
        provider,
        model,
        name: 'Claude, by Anthropic',
        account: 'Anthropic',
        send: (request) => api.requestCorrections(request),
        finish: (id, count) => api.finishCorrections(id, count),
        cancel: () => api.cancelAiRequest(),
        refresh: connections.refresh,
      });
    } else if (provider === 'openai') {
      destinations.push({
        provider,
        model,
        name: 'OpenAI',
        account: 'OpenAI',
        send: (request) => api.requestOpenaiCorrections(request),
        finish: (id, count) => api.finishOpenaiCorrections(id, count),
        cancel: () => api.cancelOpenaiRequest(),
        refresh: connections.refreshOpenaiCorrections,
      });
    }
  }
  return destinations;
}
