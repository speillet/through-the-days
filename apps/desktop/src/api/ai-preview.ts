// The browser preview's synthetic AI provider (memory.ts). It never reaches the network and
// keeps no key: Web Storage holds only whether a synthetic key was saved and how the
// simulated provider treats it, under a key of its own so erasing app data can remove it.
//
// The simulated provider lists three Claude models, of which Opus and Sonnet count as tested
// unless a test chooses otherwise. A key containing "rejected" is refused; otherwise it is
// accepted, unless a test makes the provider unreachable. Its corrections fix a few common
// English misspellings, whole words only. The native app uses the committed evaluation results
// and the real provider instead (src-tauri/src/ai).

import { DEFAULT_AI_MODEL } from '../domain/ai';
import type { AiModel, AiStatus, CommandError, Correction, CorrectionRequest, KeyCheck } from './types';

export const PREVIEW_AI_STORAGE_KEY = 'ttd-preview-ai-v1';
export const PREVIEW_OPENROUTER_STORAGE_KEY = 'ttd-preview-openrouter-v1';
export const PREVIEW_OPENROUTER_MODELS: readonly AiModel[] = [
  { id: 'example/proofreader', name: 'example/proofreader' },
  { id: 'example/proofreader-2', name: 'example/proofreader-2' },
];
export const PREVIEW_OPENAI_STORAGE_KEY = 'ttd-preview-openai-v1';
export const PREVIEW_OPENAI_MODELS: readonly AiModel[] = [
  { id: 'gpt-5.4-mini-2026-03-17', name: 'GPT-5.4 mini' },
  { id: 'synthetic-proofreader', name: 'Synthetic proofreader' },
];

export const PREVIEW_AI_MODELS: readonly AiModel[] = [
  { id: 'claude-opus-5-5', name: 'Claude Opus 5.5' },
  { id: 'claude-sonnet-5-5', name: 'Claude Sonnet 5.5' },
  { id: 'claude-haiku-5-5', name: 'Claude Haiku 5.5' },
];

export const PREVIEW_TESTED_MODELS: readonly string[] = ['claude-opus-5-5', 'claude-sonnet-5-5'];

export interface PreviewAiOptions {
  /** Models that count as tested; defaults to PREVIEW_TESTED_MODELS. */
  testedModels?: readonly string[];
  /** Synthetic correction evidence, independent of Claude and worksheet assistance. */
  openrouterCorrectionModels?: readonly string[];
  openaiCorrectionModels?: readonly string[];
  /** Models available to every accepted key; defaults to all of PREVIEW_AI_MODELS. */
  availableModels?: readonly string[];
  /** Whether the simulated provider answers; defaults to always. */
  reachable?: () => boolean;
  /**
   * Answers a correction request instead of the synthetic misspelling list: corrections, or a
   * command error such as a refusal. A promise that has not settled can be cancelled.
   */
  respond?: (
    request: CorrectionRequest,
  ) => Correction[] | CommandError | Promise<Correction[] | CommandError>;
  /** Longest text, in characters, the simulated model takes; defaults to a million. */
  contextLimit?: number;
}

/** The synthetic provider's corrections: common English misspellings, whole words only. */
const PREVIEW_FIXES: Readonly<Record<string, string>> = {
  teh: 'the',
  recieve: 'receive',
  recieved: 'received',
  dont: "don't",
  wich: 'which',
  alot: 'a lot',
  definately: 'definitely',
};

export function previewCorrections(segments: readonly string[]): Correction[] {
  const pattern = new RegExp(
    `(?<![\\p{L}\\p{N}'])(?:${Object.keys(PREVIEW_FIXES).join('|')})(?![\\p{L}\\p{N}'])`,
    'gu',
  );
  return segments.flatMap((text, segment) =>
    Array.from(text.matchAll(pattern), (match) => ({
      segment,
      start: match.index,
      end: match.index + match[0].length,
      original: match[0],
      replacement: PREVIEW_FIXES[match[0]],
    })),
  );
}

export interface PreviewAiState {
  keySaved: boolean;
  /** The simulated provider refuses this key. */
  keyRejected: boolean;
  check: KeyCheck;
  /** Models available at the last accepted check. */
  available: string[];
  model: string | null;
}

export function emptyAiState(): PreviewAiState {
  return { keySaved: false, keyRejected: false, check: 'notChecked', available: [], model: null };
}

/** Like claude::normalise_key: printable ASCII without spaces, once trimmed. */
export function normaliseKey(key: string): string | null {
  const trimmed = typeof key === 'string' ? key.trim() : '';
  if (trimmed === '' || trimmed.length > 1024 || !/^[\x21-\x7e]+$/.test(trimmed)) return null;
  return trimmed;
}

export function readAiState(value: unknown): PreviewAiState {
  if (typeof value !== 'object' || value === null) return emptyAiState();
  const state = { ...emptyAiState(), ...(value as Partial<PreviewAiState>) };
  return {
    keySaved: state.keySaved === true,
    keyRejected: state.keyRejected === true,
    check: ['notChecked', 'accepted', 'rejected', 'unreachable'].includes(state.check)
      ? state.check
      : 'notChecked',
    available: Array.isArray(state.available) ? state.available.filter((id) => typeof id === 'string') : [],
    model: typeof state.model === 'string' ? state.model : null,
  };
}

/** Like ai::status: only tested models available to the key are offered. */
export function aiStatusOf(
  state: PreviewAiState,
  tested: readonly string[],
  provider: AiStatus['provider'] = 'claude',
  catalogue: readonly AiModel[] = PREVIEW_AI_MODELS,
): AiStatus {
  const usable = state.keySaved && state.check !== 'rejected';
  const models = usable
    ? catalogue
        .filter((model) => state.available.includes(model.id) && tested.includes(model.id))
        .map((model) => ({ ...model }))
    : [];
  const chosen = state.model !== null && models.some((model) => model.id === state.model);
  return {
    provider,
    keySaved: state.keySaved,
    check: state.check,
    models,
    selectedModel: state.keySaved ? state.model : null,
    modelUnavailable: usable && state.model !== null && !chosen,
    ready: usable && chosen,
  };
}

/** Applies a simulated key check, preselecting the default model when it is offered. */
export function checkedAiState(
  state: PreviewAiState,
  options: PreviewAiOptions,
  tested: readonly string[],
  defaultModel: string = DEFAULT_AI_MODEL,
): PreviewAiState {
  if (!(options.reachable?.() ?? true)) return { ...state, check: 'unreachable' };
  if (state.keyRejected) return { ...state, check: 'rejected' };
  const available = [...(options.availableModels ?? PREVIEW_AI_MODELS.map((model) => model.id))];
  const next: PreviewAiState = { ...state, check: 'accepted', available };
  if (next.model === null && available.includes(defaultModel) && tested.includes(defaultModel)) {
    next.model = defaultModel;
  }
  return next;
}
