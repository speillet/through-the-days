import type { OpenAiApi } from "../cbt-types";
import type { AiAssistancePort } from "../ports/ai";
import type { CommandError, Correction, ErrorCode } from "../types";
import {
  PREVIEW_AI_STORAGE_KEY,
  PREVIEW_TESTED_MODELS,
  aiStatusOf,
  checkedAiState,
  emptyAiState,
  normaliseKey,
  previewCorrections,
  readAiState,
  type PreviewAiOptions,
  type PreviewAiState,
} from "../ai-preview";

export interface MemoryAiContext {
  storage: Storage;
  cancelOpenai?():void;
  options: PreviewAiOptions;
  failure(code: ErrorCode): CommandError;
  isFailure(value: unknown): value is CommandError;
}

export function createMemoryAiAdapter(
  context: MemoryAiContext,
): AiAssistancePort & OpenAiApi {
  const { storage, options, failure, isFailure } = context;
  const testedModels = options.testedModels ?? PREVIEW_TESTED_MODELS;
  let cancelRequest: (() => void) | null = null;
  let requestCount = 0;

  function loadAi(): PreviewAiState {
    try {
      const raw = storage.getItem(PREVIEW_AI_STORAGE_KEY);
      return raw ? readAiState(JSON.parse(raw)) : emptyAiState();
    } catch {
      return emptyAiState();
    }
  }

  function commitAi(state: PreviewAiState) {
    try {
      storage.setItem(PREVIEW_AI_STORAGE_KEY, JSON.stringify(state));
    } catch {
      // The native settings file can fail while the session remains usable.
    }
    return aiStatusOf(state, testedModels);
  }

  return {
    async openaiStatus() {
      return {
        provider: "openai",
        keySaved: false,
        check: "notChecked",
        models: [],
        selectedModel: null,
        modelUnavailable: false,
        ready: false,
      };
    },
    async saveOpenaiKey() {
      throw failure("aiKeychain");
    },
    async checkOpenaiKey() {
      throw failure("aiNoKey");
    },
    async removeOpenaiKey() {
      return this.openaiStatus();
    },
    async selectOpenaiModel() {
      throw failure("aiModel");
    },
    async requestCbtSuggestions() {
      throw failure("aiNotReady");
    },
    async cancelOpenaiRequest() {context.cancelOpenai?.();},

    async aiStatus() {
      return aiStatusOf(loadAi(), testedModels);
    },

    async saveAiKey(key) {
      const normalised = normaliseKey(key);
      if (normalised === null) throw failure("aiKeyFormat");
      const saved: PreviewAiState = {
        ...loadAi(),
        keySaved: true,
        keyRejected: normalised.includes("rejected"),
        check: "notChecked",
        available: [],
      };
      return commitAi(checkedAiState(saved, options, testedModels));
    },

    async checkAiKey() {
      const state = loadAi();
      if (!state.keySaved) throw failure("aiNoKey");
      return commitAi(checkedAiState(state, options, testedModels));
    },

    async removeAiKey() {
      return commitAi(emptyAiState());
    },

    async selectAiModel(model) {
      const state = loadAi();
      if (
        !aiStatusOf(state, testedModels).models.some(
          (offered) => offered.id === model,
        )
      ) {
        throw failure("aiModel");
      }
      return commitAi({ ...state, model });
    },

    async requestCorrections(request) {
      if (request.segments.every((segment) => segment.trim() === "")) {
        return { requestId: "", corrections: [] };
      }
      const state = loadAi();
      if (!state.keySaved) throw failure("aiNoKey");
      const status = aiStatusOf(state, testedModels);
      if (status.modelUnavailable) throw failure("aiModelUnavailable");
      if (!status.ready || status.selectedModel !== request.model)
        throw failure("aiNotReady");
      if (!(options.reachable?.() ?? true)) throw failure("aiUnavailable");
      const length = request.segments.reduce(
        (total, segment) => total + Array.from(segment).length,
        0,
      );
      if (length > (options.contextLimit ?? 1_000_000))
        throw failure("aiTooLong");
      requestCount += 1;
      const requestId = `preview-request-${requestCount}`;
      const answer = await new Promise<Correction[] | CommandError>(
        (resolve, reject) => {
          cancelRequest = () => reject(failure("aiCancelled"));
          Promise.resolve(
            options.respond
              ? options.respond(request)
              : previewCorrections(request.segments),
          ).then(resolve, reject);
        },
      ).finally(() => {
        cancelRequest = null;
      });
      if (isFailure(answer))
        throw { code: answer.code, message: answer.message };
      return {
        requestId,
        corrections: answer.map((correction) => ({ ...correction })),
      };
    },

    async finishCorrections() {},

    async cancelAiRequest() {
      cancelRequest?.();
    },
  };
}
