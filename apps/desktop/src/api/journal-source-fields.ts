// Permission-aware D-017 text fields shared by synthetic journal projections.
import type { Entry } from "@through-the-days/contracts";
import { documentText } from "../domain/entry";
export function fields(entry: Entry): [string, string, string][] {
  const r = entry.reflection;
  return [
    ["title", "Title", entry.title],
    ["writing", "Writing", documentText(entry.document)],
    ["intention", "Today's intention", r.intention],
    ["proudOf", "What I'm proud of", r.proudOf],
    ["difficulty", "Main difficulty", r.difficulty],
    ["nextStep", "Next small step", r.nextStep],
    ["helped", "What helped", r.helped],
    ["learned", "What I learned", r.learned],
    ["anotherEmotion", "Your emotion word", entry.anotherEmotion],
    ...entry.actions.map((a): [string, string, string] => [
      `action:${a.id}`,
      "Reported action",
      a.text,
    ]),
    ...entry.wins
      .filter((w) => w.includeInInsights)
      .map((w): [string, string, string] => [
        `win:${w.id}`,
        "Small win",
        w.text,
      ]),
  ];
}
