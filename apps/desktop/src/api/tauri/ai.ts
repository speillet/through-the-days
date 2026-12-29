import type { OpenAiApi } from "../cbt-types";
import type { AiAssistancePort } from "../ports/ai";
import type { AiStatus, CorrectionsResult } from "../types";
import type { CbtResult } from "../cbt-types";
import { call } from "./shared";

export function createAiAdapter(): AiAssistancePort & OpenAiApi {
  return {
    openaiStatus: () => call<AiStatus>("openai_status"),
    saveOpenaiKey: (key) => call<AiStatus>("save_openai_key", { key }),
    checkOpenaiKey: () => call<AiStatus>("check_openai_key"),
    removeOpenaiKey: () => call<AiStatus>("remove_openai_key"),
    selectOpenaiModel: (model) =>
      call<AiStatus>("select_openai_model", { model }),
    requestCbtSuggestions: (request) =>
      call<CbtResult>("request_cbt_suggestions", { request }),
    cancelOpenaiRequest: async () => {
      await call<null>("cancel_openai_request");
    },
    openaiCorrectionStatus: () => call<AiStatus>("openai_correction_status"),
    selectOpenaiCorrectionModel: (model) =>
      call<AiStatus>("select_openai_correction_model", { model }),
    requestOpenaiCorrections: (request) =>
      call<CorrectionsResult>("request_openai_corrections", { request }),
    finishOpenaiCorrections: async (requestId, accepted) => {
      await call<null>("finish_openai_corrections", { requestId, accepted });
    },
    openrouterStatus: () => call<AiStatus>("openrouter_status"),
    saveOpenrouterKey: (key) => call<AiStatus>("save_openrouter_key", { key }),
    checkOpenrouterKey: () => call<AiStatus>("check_openrouter_key"),
    removeOpenrouterKey: () => call<AiStatus>("remove_openrouter_key"),
    selectOpenrouterModel: (model) =>
      call<AiStatus>("select_openrouter_model", { model }),
    cancelOpenrouterRequest: async () => {
      await call<null>("cancel_openrouter_request");
    },
    requestOpenrouterCorrections: (request) =>
      call<CorrectionsResult>("request_openrouter_corrections", { request }),
    finishOpenrouterCorrections: async (requestId, accepted) => {
      await call<null>("finish_openrouter_corrections", { requestId, accepted });
    },
    aiStatus: () => call<AiStatus>("ai_status"),
    saveAiKey: (key) => call<AiStatus>("save_ai_key", { key }),
    checkAiKey: () => call<AiStatus>("check_ai_key"),
    removeAiKey: () => call<AiStatus>("remove_ai_key"),
    selectAiModel: (model) => call<AiStatus>("select_ai_model", { model }),
    requestCorrections: (request) =>
      call<CorrectionsResult>("request_corrections", { request }),
    finishCorrections: async (requestId, accepted) => {
      await call<null>("finish_corrections", { requestId, accepted });
    },
    cancelAiRequest: async () => {
      await call<null>("cancel_ai_request");
    },
  };
}
