import type { AiStatus, CorrectionRequest, CorrectionsResult } from "../types";
import type { OpenAiApi } from "../cbt-types";

/** Consent-bounded assistance and device-local provider configuration. */
export interface AiAssistancePort extends OpenAiApi {
  aiStatus(): Promise<AiStatus>;
  saveAiKey(key: string): Promise<AiStatus>;
  checkAiKey(): Promise<AiStatus>;
  removeAiKey(): Promise<AiStatus>;
  selectAiModel(model: string): Promise<AiStatus>;
  requestCorrections(request: CorrectionRequest): Promise<CorrectionsResult>;
  finishCorrections(requestId: string, accepted: number): Promise<void>;
  cancelAiRequest(): Promise<void>;
}
