import { useCallback, useEffect, useRef, useState } from "react";
import type {
  MemoryQuery,
  MemoryResult,
  MemorySourceRef,
  QuestionAnswerView,
  QuestionKeep,
  QuestionManifest,
  QuestionPreview,
  QuestionResult,
  QuestionReview,
  QuestionStatus,
} from "@through-the-days/contracts";
import {
  toCommandError,
  useMemoryPort,
  useQuestionPort,
} from "../../api/client";
import { registerFlusher } from "../../state/flush";
import { useLeaveGuard } from "../../state/navigation";
interface State {
  local: MemoryResult | null;
  status: QuestionStatus | null;
  answers: QuestionAnswerView[] | null;
  preview: QuestionPreview | null;
  result: QuestionResult | null;
  manifest: QuestionManifest | null;
  error: string | null;
  busy: boolean;
  loading: boolean;
  changed: boolean;
}
const initial: State = {
  local: null,
  status: null,
  answers: null,
  preview: null,
  result: null,
  manifest: null,
  error: null,
  busy: false,
  loading: true,
  changed: false,
};
export function useQuestions() {
  const api = useQuestionPort(),
    memory = useMemoryPort();
  const [state, set] = useState<State>(initial);
  const mounted = useRef(false),
    epoch = useRef(0),
    reads = useRef(0),
    pending = useRef(false),
    remote = useRef(false);
  const writing = useRef<Promise<boolean> | null>(null);
  useLeaveGuard(() => writing.current === null);
  useEffect(
    () =>
      registerFlusher({
        hasPending: () => writing.current !== null,
        flush: () => writing.current,
      }),
    [],
  );
  const reload = useCallback(async () => {
    const version = ++reads.current;
    if (mounted.current) set((s) => ({ ...s, loading: true }));
    const [answers, status] = await Promise.allSettled([
      api.getQuestionAnswers(),
      api.journalQuestionStatus(),
    ]);
    if (!mounted.current || version !== reads.current) return;
    set((s) => ({
      ...s,
      loading: false,
      answers: answers.status === "fulfilled" ? answers.value : null,
      status: status.status === "fulfilled" ? status.value : null,
      error:
        answers.status === "rejected"
          ? toCommandError(answers.reason).message
          : status.status === "rejected"
            ? toCommandError(status.reason).message
            : s.error,
    }));
  }, [api]);
  const cancel = useCallback(() => {
    epoch.current++;
    if (remote.current) {
      remote.current = false;
      void api.cancelJournalQuestion().catch(() => {});
    }
    if (mounted.current)
      set((s) => ({ ...s, preview: null, result: null, manifest: null }));
  }, [api]);
  useEffect(() => {
    mounted.current = true;
    void reload();
    const invalidate = () => {
      cancel();
      reads.current++;
      set((s) => ({ ...s, local: null, answers: null, changed: true }));
      void reload();
    };
    window.addEventListener("journal-changed", invalidate);
    window.addEventListener("ai-changed", invalidate);
    window.addEventListener("focus", invalidate);
    return () => {
      mounted.current = false;
      reads.current++;
      cancel();
      window.removeEventListener("journal-changed", invalidate);
      window.removeEventListener("ai-changed", invalidate);
      window.removeEventListener("focus", invalidate);
    };
  }, [cancel, reload]);
  function run<T>(
    write: boolean,
    action: () => Promise<T>,
    apply?: (value: T) => void,
  ): Promise<boolean> {
    if (pending.current) return Promise.resolve(false);
    pending.current = true;
    set((s) => ({ ...s, busy: true, error: null }));
    const version = epoch.current;
    const task = Promise.resolve()
      .then(action)
      .then(async (value) => {
        if (mounted.current && version === epoch.current) apply?.(value);
        if (write && mounted.current) await reload();
        return mounted.current && (write || version === epoch.current);
      })
      .catch((reason) => {
        if (mounted.current && (write || version === epoch.current)) {
          set((s) => ({ ...s, error: toCommandError(reason).message }));
          if (["conflict", "notFound"].includes(toCommandError(reason).code)) {
            cancel();
            set((s) => ({ ...s, local: null, answers: null, changed: true }));
            void reload();
          }
        }
        return false;
      })
      .finally(() => {
        pending.current = false;
        writing.current = null;
        if (mounted.current) set((s) => ({ ...s, busy: false }));
      });
    if (write) writing.current = task;
    return task;
  }
  return {
    ...state,
    cancel,
    resetSearch: () => {
      cancel();
      set((s) => ({ ...s, local: null }));
    },
    retry: () => {
      set((s) => ({ ...s, error: null }));
      void reload();
    },
    search: (query: MemoryQuery) => {
      cancel();
      return run(
        false,
        () => memory.lookingBack(query),
        (local) => set((s) => ({ ...s, local, changed: false })),
      );
    },
    prepare: (
      model: string,
      question: string,
      query: MemoryQuery,
      chosen: MemorySourceRef[],
    ) => {
      cancel();
      remote.current = true;
      return run(
        false,
        () => api.prepareJournalQuestion(model, question, query, chosen),
        (preview) =>
          set((s) => ({ ...s, preview, manifest: preview.manifest })),
      );
    },
    send: () => {
      const preview = state.preview;
      if (!preview) return Promise.resolve(false);
      set((s) => ({ ...s, preview: null }));
      return run(
        false,
        () => api.sendJournalQuestion(preview.id),
        (result) => set((s) => ({ ...s, result, manifest: preview.manifest })),
      );
    },
    save: (operationId: string, title: string, keep: QuestionKeep[]) => {
      const result = state.result;
      if (!result) return Promise.resolve(false);
      return run(true, () =>
        api.saveQuestionAnswer(result.id, operationId, title, keep),
      );
    },
    review: (
      answer: QuestionAnswerView,
      index: number,
      review: QuestionReview,
    ) =>
      run(true, () =>
        api.reviewQuestionInterpretation(
          answer.answer.id,
          answer.answer.revision,
          index,
          review,
        ),
      ),
    remove: (answer: QuestionAnswerView) =>
      run(true, () =>
        api.deleteQuestionAnswer(answer.answer.id, answer.answer.revision),
      ),
  };
}
