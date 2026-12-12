# Interface verification and CI diagnosis

## Observed failure classes

The December 4, 2026 audit inspected nineteen failure-labelled Application runs from November 23 through December 3. Fifteen failed the old **Interface (TypeScript)** job: eight at unit/component tests and seven at browser tests. **Type-check succeeded in all fifteen.** The job combined three different checks under one name. Separately, an overall cancelled run had a failed interface job; cancellation was not the cause of that test failure.

| Actual failure | Evidence | Resolution |
|---|---|---|
| Long global emotion-search journey exceeded its whole-test budget | [Run 47064553192](https://github.com/speillet/through-the-days/actions/runs/47064553192), 181/182 browser cases passed | Existing bounded family journeys keep every global match and real centre click. |
| Reminder assertion ran before asynchronous App startup settled | [Run 46907196671](https://github.com/speillet/through-the-days/actions/runs/46907196671), 633/634 unit cases passed | Existing async `act` startup synchronization preserves visibility and one-time reminder assertions. |
| Midnight rollover assertion ran before the asynchronous focus refresh settled | [Run 46725209601](https://github.com/speillet/through-the-days/actions/runs/46725209601), 609/610 unit cases passed | Five immediate focus-refresh tests now await async `act`; date, focus and persisted-entry assertions remain. |
| Long synthetic text was entered character by character in a broad CRUD case | [Run 47062806305](https://github.com/speillet/through-the-days/actions/runs/47062806305), interface failed before the overall run was cancelled | Existing clipboard fixture entry retains the CRUD assertions; per-character autosave has separate tests. |
| A keyboard test sent its first shortcut before the real listener was ready | [Run 46128295153](https://github.com/speillet/through-the-days/actions/runs/46128295153) | Existing readiness probe precedes the tested shortcut. The separate crates.io DNS failure was infrastructure. |

The other failed workflows included Rust compiler errors already repaired in the native/core suites. They were not TypeScript diagnostics. The compiler configuration already covers application source, tests and all three Vite/Vitest/Playwright configurations with strict and unused-symbol checks; widening exclusions or weakening types would not repair the observed failures.

## One local verification route

```sh
npm ci
npx playwright install webkit chromium  # Once, or after a browser-version update.
make check                            # Equivalent to npm run verify:ui.
```

`verify:ui` runs these same stages used by CI, stopping at the first failure:

1. `npm run check`: the locked TypeScript compiler checks source, tests and configuration.
2. `npm run test:hooks`: synthetic temporary Git repositories verify the local push guards.
3. `npm run test:ci`: Vitest with `CI=true`, two workers and the existing 15-second per-test bound.
4. `npm run test:e2e:ci`: the complete WebKit/Chromium suite with `CI=true`, two workers and a fresh compiled test server.

The existing browser test/expect deadlines and retry setting are unchanged. The CI environment also refuses focused-only tests. A running preview is not reused as evidence for another commit. If a separate checkout is using the default test port, choose a free one with `TTD_E2E_PORT=1445 make check` and use the same environment for the push.

All checks use synthetic records. They neither open an installed application/personal journal nor make paid model requests. These software checks do not close original physical keyboard, VoiceOver, Keychain/dialog, exFAT or OS-offline acceptance.

## Automatic pre-push protection

The root `prepare` script runs the installer during `npm ci`. It installs a small managed hook only when there is no configured custom hook path or existing unrelated hook. It changes no Git configuration and preserves existing custom/symbolic hooks. CI and source archives skip local hook installation. Existing custom-hook users can call `npm run verify:ui` from their own workflow.

For a branch update, the versioned hook requires the pushed commit to be the current checkout and the working tree, including untracked files, to be clean. Relevant interface/build/lock/workflow/shared-asset changes then run the full verification route, followed by another identity/cleanliness check. A successful check therefore describes the commit being sent; local uncommitted fixes cannot make a broken committed version appear valid. When the validator is committed, a missing, edited, empty or symbolic local copy is refused before dispatch.

Deletion/tag-only pushes and documentation/Rust-only updates do not need the interface pipeline. A new branch uses the available remote-main merge base; an unknown baseline conservatively runs verification. Worktrees share the managed shim but dispatch to their own versioned validator. Older branches without that validator are explicitly identified and retain their prior behavior until updated from main. The hook does not install dependencies or browsers during a push. A missing dependency/browser or failed test stops the push with its actual error.

## GitHub check names and reports

The Application workflow exposes **TypeScript**, **Unit tests**, **Browser tests (WebKit and Chromium)**, **Journal core (Rust)** and **Desktop shell (macOS)**. **Validate OpenSpec** remains in the Specifications workflow. The compiler check contains only compilation; tests cannot be mislabeled as compiler errors.

Unit tests include the interface suite and the synthetic push-guard contracts. Vitest writes `apps/desktop/test-results/vitest.xml`. Playwright keeps its HTML report in `apps/desktop/playwright-report/` and failure traces under `apps/desktop/test-results/playwright/`. Separate directories prevent a browser run from deleting the unit report.

Both test jobs upload their synthetic reports after success or failure, unless the run is cancelled, with seven-day retention. Artifact names include the run ID and attempt. Start diagnosis at the failed step and inspect its report/trace; a real assertion failure, an asynchronous readiness race, a bounded-workload timeout and a runner/network failure require different repairs. A green local run reduces avoidable failures but cannot guarantee that every future test or infrastructure failure is impossible.

## Verification recorded on December 4

The shared route passes TypeScript, all 21 temporary-Git/fake-verifier contracts, all 689 interface cases and all 218 WebKit/Chromium cases. The unit XML retains 689 passing cases after the browser suite completes; the browser HTML report is produced separately. The complete Today suite passes 40 cases, and ten independent processes pass its historical midnight scenario with the CI settings.

The hook contracts caught two installation/dispatch defects before publication: canonicalizing a symbolic hook directory before checking it, and treating a locally missing/altered committed validator as an older branch. Both regressions now pass, together with worktree dispatch, custom-hook/configuration preservation, dirty-tree checks, changed-HEAD detection, source-archive handling and verifier failure propagation. No live Git configuration was changed. The temporary unpublished dispatcher used during development was byte-verified before replacement; existing user hooks are preserved.

Shell syntax and workflow YAML parsing pass. Strict specification validation passes 31 items and both archived changes. This work preserves product behavior and its existing date/slot requirements; it requires no main-spec edit or new product-change archive and does not discharge physical native acceptance.


## Bounded browser journeys on December 12

[PR #166's first browser run](https://github.com/speillet/through-the-days/actions/runs/48963370241)
passes 236/238 cases but expires two broad WebKit journeys at their unchanged
30-second whole-test limit. Traces show ordinary individual waits (the longest
completed operation in the initial AI-settings failure is about 2.8 seconds),
not a TypeScript diagnostic or a semantic-topic assertion failure.

The Claude save/select/restart/remove journey now keeps its lifecycle and secret
non-retention assertions together; the two original accessibility audits run as
separate bounded cases in the same no-key and connected-key states. Gentle view
has separate goal-surface and keyword/source journeys, each starting with actual
synthetic goal and keyword records. All original source, history, reminder,
pinned-surface, accessibility and cross-domain record-preservation assertions
remain. Browser deadlines, expect bounds, retries and workers are unchanged.
This changes test organisation only; product specs require no additional delta.
