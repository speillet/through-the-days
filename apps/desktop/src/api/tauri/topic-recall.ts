import type {
  TopicRecallPort,
  TopicRecallChoice,
  TopicRecallReport,
} from "@through-the-days/contracts";
import { call } from "./shared";
export function createTopicRecallAdapter(): TopicRecallPort {
  return {
    topicRecallOptions: () => call<TopicRecallChoice[]>("topic_recall_options"),
    recallTopic: (query) => call<TopicRecallReport>("recall_topic", { query }),
  };
}
