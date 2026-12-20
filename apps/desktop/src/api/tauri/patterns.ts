import type {
  PatternOptions,
  PatternReport,
  PatternsPort,
} from "@through-the-days/contracts";
import { call } from "./shared";
export function createPatternsAdapter(): PatternsPort {
  return {
    patternOptions: () => call<PatternOptions>("personal_pattern_options", {}),
    personalPatterns: (request) =>
      call<PatternReport>("personal_patterns", { request }),
  };
}
