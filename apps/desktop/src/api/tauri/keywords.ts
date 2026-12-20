import type {
  KeywordLibrary,
  KeywordPort,
  KeywordReport,
  TagLibrary,
} from "@through-the-days/contracts";
import { call } from "./shared";
export function createKeywordAdapter(): KeywordPort {
  return {
    getKeywordLibrary: () => call<KeywordLibrary>("get_keyword_library"),
    saveKeyword: (keyword, revision) =>
      call<KeywordLibrary>("save_keyword", { keyword, revision }),
    deleteKeyword: (id, revision) =>
      call<KeywordLibrary>("delete_keyword", { id, revision }),
    analyseKeywords: (request) =>
      call<KeywordReport>("analyse_keywords", { request }),
    approveKeywordTag: (suggestion, revision) =>
      call<TagLibrary>("approve_keyword_tag", { suggestion, revision }),
  };
}
