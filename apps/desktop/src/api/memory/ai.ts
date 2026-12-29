import type { AiAssistancePort } from "../ports/ai";
import type { AiModel, AiProvider, AiStatus, CommandError, Correction, ErrorCode } from "../types";
import {
  PREVIEW_AI_STORAGE_KEY,
  PREVIEW_AI_MODELS,
  PREVIEW_OPENAI_STORAGE_KEY,
  PREVIEW_OPENAI_MODELS,
  PREVIEW_OPENROUTER_MODELS,
  PREVIEW_OPENROUTER_STORAGE_KEY,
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
  cancelOpenai?(): void;
  options: PreviewAiOptions;
  failure(code: ErrorCode): CommandError;
  isFailure(value: unknown): value is CommandError;
}

type PreviewProvider = Pick<
  AiAssistancePort,
  | "aiStatus"
  | "saveAiKey"
  | "checkAiKey"
  | "removeAiKey"
  | "selectAiModel"
  | "requestCorrections"
  | "finishCorrections"
  | "cancelAiRequest"
>;

function previewProvider(
  context: MemoryAiContext,
  provider: AiProvider,
  storageKey: string,
  catalogue: readonly AiModel[],
  testedModels: readonly string[],
): PreviewProvider {
  const { storage, options, failure, isFailure } = context;
  const statusOf = (state: PreviewAiState) => aiStatusOf(state, testedModels, provider, catalogue);
  const checked = (state: PreviewAiState) =>
    checkedAiState(
      state,
      {
        ...options,
        availableModels:
          provider === "claude" ? options.availableModels : catalogue.map((m) => m.id),
      },
      testedModels,
      provider === "openrouter" ? (catalogue.find((m) => testedModels.includes(m.id))?.id ?? "") : catalogue[0].id,
    );
  let cancelRequest: (() => void) | null = null;
  let requestCount = 0;

  function loadAi(): PreviewAiState {
    try {
      const raw = storage.getItem(storageKey);
      return raw ? readAiState(JSON.parse(raw)) : emptyAiState();
    } catch {
      return emptyAiState();
    }
  }

  function commitAi(state: PreviewAiState) {
    try {
      storage.setItem(storageKey, JSON.stringify(state));
    } catch {
      // The native settings file can fail while the session remains usable.
    }
    return statusOf(state);
  }

  return {
    async aiStatus() {
      return statusOf(loadAi());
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
      cancelRequest?.();
      return commitAi(checked(saved));
    },

    async checkAiKey() {
      const state = loadAi();
      if (!state.keySaved) throw failure("aiNoKey");
      return commitAi(checked(state));
    },

    async removeAiKey() {
      cancelRequest?.();
      return commitAi(emptyAiState());
    },

    async selectAiModel(model) {
      const state = loadAi();
      if (!statusOf(state).models.some((offered) => offered.id === model)) {
        throw failure("aiModel");
      }
      cancelRequest?.();
      return commitAi({ ...state, model });
    },

    async requestCorrections(request) {
      if (request.segments.every((segment) => segment.trim() === "")) {
        return { requestId: "", corrections: [] };
      }
      const state = loadAi();
      if (!state.keySaved) throw failure("aiNoKey");
      const status = statusOf(state);
      if (status.modelUnavailable) throw failure("aiModelUnavailable");
      if (!status.ready || status.selectedModel !== request.model) throw failure("aiNotReady");
      if (!(options.reachable?.() ?? true)) throw failure("aiUnavailable");
      const length = request.segments.reduce(
        (total, segment) => total + Array.from(segment).length,
        0,
      );
      if (length > (options.contextLimit ?? 1_000_000)) throw failure("aiTooLong");
      requestCount += 1;
      const requestId =
        provider === "claude"
          ? `preview-request-${requestCount}`
          : `preview-${provider}-${requestCount}`;
      cancelRequest?.();
      const current = requestCount;
      const answer = await new Promise<Correction[] | CommandError>((resolve, reject) => {
        cancelRequest = () => reject(failure("aiCancelled"));
        Promise.resolve(
          options.respond ? options.respond(request) : previewCorrections(request.segments),
        ).then(resolve, reject);
      }).finally(() => {
        if (current === requestCount) cancelRequest = null;
      });
      if (isFailure(answer)) throw { code: answer.code, message: answer.message };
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

export function createMemoryAiAdapter(context: MemoryAiContext): AiAssistancePort {
  const claude = previewProvider(
    context,
    "claude",
    PREVIEW_AI_STORAGE_KEY,
    PREVIEW_AI_MODELS,
    context.options.testedModels ?? PREVIEW_TESTED_MODELS,
  );
  const openrouter = previewProvider(
    context,
    "openrouter",
    PREVIEW_OPENROUTER_STORAGE_KEY,
    PREVIEW_OPENROUTER_MODELS,
    context.options.openrouterCorrectionModels ?? PREVIEW_OPENROUTER_MODELS.map((m) => m.id),
  );
  const openai = previewProvider(
    context,
    "openai",
    PREVIEW_OPENAI_STORAGE_KEY,
    PREVIEW_OPENAI_MODELS,
    context.options.openaiCorrectionModels ?? PREVIEW_OPENAI_MODELS.map((m) => m.id),
  );
  // The browser has no evaluated OpenAI worksheet model. A correction cannot enable one.
  const worksheet = (status: AiStatus): AiStatus => ({
    ...status,
    models: [],
    selectedModel: null,
    modelUnavailable: false,
    ready: false,
  });
  return {
    ...claude,
    openrouterStatus: openrouter.aiStatus,
    saveOpenrouterKey: openrouter.saveAiKey,
    checkOpenrouterKey: openrouter.checkAiKey,
    removeOpenrouterKey: openrouter.removeAiKey,
    selectOpenrouterModel: openrouter.selectAiModel,
    requestOpenrouterCorrections: openrouter.requestCorrections,
    finishOpenrouterCorrections: openrouter.finishCorrections,
    cancelOpenrouterRequest: openrouter.cancelAiRequest,
    openaiCorrectionStatus: openai.aiStatus,
    selectOpenaiCorrectionModel: openai.selectAiModel,
    requestOpenaiCorrections: openai.requestCorrections,
    finishOpenaiCorrections: openai.finishCorrections,
    openaiStatus: async () => worksheet(await openai.aiStatus()),
    saveOpenaiKey: async (key) => worksheet(await openai.saveAiKey(key)),
    checkOpenaiKey: async () => worksheet(await openai.checkAiKey()),
    removeOpenaiKey: async () => worksheet(await openai.removeAiKey()),
    async selectOpenaiModel() {
      throw context.failure("aiModel");
    },
    async requestCbtSuggestions() {
      throw context.failure("aiNotReady");
    },
    async cancelOpenaiRequest() {
      context.cancelOpenai?.();
      await openai.cancelAiRequest();
    },
  };
}
