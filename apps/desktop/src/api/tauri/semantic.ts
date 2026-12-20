import type {
  SemanticTopicPort,
  TopicStatus,
  TopicPreview,
  TopicResult,
  SemanticSourceChoice,
  SemanticRunView,
} from "@through-the-days/contracts";
import { call } from "./shared";
export function createSemanticTopicAdapter(): SemanticTopicPort {
  return {
    semanticTopicStatus: () => call<TopicStatus>("semantic_topic_status"),
    semanticTopicSources: (from, to) =>
      call<SemanticSourceChoice[]>("semantic_topic_sources", { from, to }),
    prepareSemanticTopics: (model, selection) =>
      call<TopicPreview>("prepare_semantic_topics", { model, selection }),
    sendSemanticTopics: (id) =>
      call<TopicResult>("send_semantic_topics", { id }),
    saveSemanticTopics: (id, operationId) =>
      call<SemanticRunView>("save_semantic_topics", { id, operationId }),
    getSemanticRuns: (keywordId) =>
      call<SemanticRunView[]>("get_semantic_runs", { keywordId }),
    reviewSemanticMatch: (id, revision, passageId, review) =>
      call<SemanticRunView>("review_semantic_match", {
        id,
        revision,
        passageId,
        review,
      }),
    deleteSemanticRun: (id, revision) =>
      call<void>("delete_semantic_run", { id, revision }),
  };
}
