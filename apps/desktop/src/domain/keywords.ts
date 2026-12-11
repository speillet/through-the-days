import type {
  Keyword,
  KeywordLibrary,
  KeywordMethod,
} from "@through-the-days/contracts";
export const emptyKeywordLibrary = (): KeywordLibrary => ({
  revision: 0,
  keywords: [],
  runs: [],
});
export const newKeyword = (term: string): Keyword => ({
  id: crypto.randomUUID(),
  revision: 0,
  term: term.trim(),
  forms: [],
  caseSensitive: false,
  hidden: false,
  tagId: null,
});
export const KEYWORD_ALGORITHM = "journal-keywords-v1";
export const KEYWORD_TOKENIZATION = "journal-words-v1-graphemes-1.13.3";
export const KEYWORD_OFFSETS = "utf16-code-units-half-open-field-v1";
export const keywordMethodLabel = (method: KeywordMethod) =>
  method === "exact" ? "Exact matches" : "Approved word family";
export const keywordNormalization = (sensitive: boolean) =>
  sensitive
    ? "literal-case-sensitive-v1"
    : "unicode-scalar-lowercase-accents-preserved-v1";
export const normalizeKeyword = (text: string, sensitive: boolean) =>
  sensitive ? text : [...text].map((c) => c.toLowerCase()).join("");

export const isValidKeywordTerm = (term: string): boolean =>
  term.trim() === term &&
  !!term &&
  [...term].length <= 160 &&
  !/\p{Cc}/u.test(term) &&
  /[\p{Alphabetic}\p{N}]/u.test(term);
