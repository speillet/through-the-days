import type {
  Keyword,
  KeywordLibrary,
  KeywordReport,
  KeywordRequest,
  KeywordTagSuggestion,
} from "../keyword-types";
import type { TagLibrary } from "../tag-types";
/** Local calculations and approved word families; no remote provider or goal mutations. */
export interface KeywordPort {
  getKeywordLibrary(): Promise<KeywordLibrary>;
  saveKeyword(keyword: Keyword, revision: number): Promise<KeywordLibrary>;
  deleteKeyword(id: string, revision: number): Promise<KeywordLibrary>;
  analyseKeywords(request: KeywordRequest): Promise<KeywordReport>;
  approveKeywordTag(
    suggestion: KeywordTagSuggestion,
    revision: number,
  ): Promise<TagLibrary>;
}
