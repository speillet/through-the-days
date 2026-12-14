import type {
  QuestionPort,
  QuestionAnswerView,
  QuestionStatus,
  QuestionPreview,
  QuestionResult,
} from "@through-the-days/contracts";
import { call } from "./shared";
export function createQuestionAdapter(): QuestionPort {
  return {
    journalQuestionStatus: () =>
      call<QuestionStatus>("journal_question_status", {}),
    prepareJournalQuestion: (model, question, query, chosen) =>
      call<QuestionPreview>("prepare_journal_question", {
        model,
        question,
        query,
        chosen,
      }),
    sendJournalQuestion: (id) =>
      call<QuestionResult>("send_journal_question", { id }),
    saveQuestionAnswer: (id, operationId, title, keep) =>
      call<QuestionAnswerView>("save_question_answer", {
        id,
        operationId,
        title,
        keep,
      }),
    getQuestionAnswers: () =>
      call<QuestionAnswerView[]>("get_question_answers", {}),
    reviewQuestionInterpretation: (id, revision, index, review) =>
      call<QuestionAnswerView>("review_question_interpretation", {
        id,
        revision,
        index,
        review,
      }),
    deleteQuestionAnswer: (id, revision) =>
      call<void>("delete_question_answer", { id, revision }),
    cancelJournalQuestion: () => call<void>("cancel_openai_request", {}),
  };
}
