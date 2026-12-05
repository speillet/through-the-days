# Path timeline workflow

`PathView` is the public screen facade. Local modules own range math, query/data indexing, layer presentation and milestone interaction.

- Preserve date limits, filter scope, insight permissions, query generations and return navigation.
- Do not add a second timeline store or import Practice persistence internals.
- Use Reading/Journal/Practice ports only for the exact operations each module needs.
- Keep generated layout and user-authored milestones separate.
- Focused checks: `npm test -- --run src/features/reading/ReadingNavigation.test.tsx src/features/reading/ReadingQueries.test.tsx src/features/reading/Reading.test.tsx`.
