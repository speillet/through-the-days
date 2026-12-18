# Practice models independent of persistence

## Confirmed constraints

Practice paths, action plans and guided answers are independent authored records. A shared transaction owns path/attempt/link creation and retry identities. Existing recovery, provenance, source permission, optimistic revision, retained-history and thirty-day Trash behavior must remain identical. Original ACT and reviewed CBT contents remain immutable.

Current composition baseline on main `5a5ed67`:

| File | Lines | Coupling |
| --- | ---: | --- |
| `domains/practice/paths.rs` | 958 | Path model/validation, source/provenance checks, SQLite and an action-plan-owned review clock |
| `domains/practice/action_plans.rs` | 571 | Plan model/validation, shared clock policy, source lookup, acknowledged updates and SQLite |

Behavioral characterization uses the agreed public `Journal` interface with real temporary SQLite. Existing tests already cover ambiguous/nonexistent local times, changed historical time-zone rules, frozen payloads, retries, provenance, separate answers/outcomes, source permissions and encrypted restoration. Architecture guards enforce source ownership rather than substituting for these behavioral tests.

## Engineering design

Introduce `domains/practice/model/{action_plan,path,schedule}.rs`. Domain models own fields, validation and acknowledged-update rules; the schedule policy owns local-time resolution and recorded-instant preservation independently of either aggregate. Models depend on shared value types, calendar/date checks and existing command errors. They import no `Journal`, SQLite, filesystem, provider or shell adapter.

Keep the established `action_plans` and `paths` exports so callers and serialized payloads do not change. The application service obtains the acknowledged previous record, resolves any initial source through its owner and asks the model to produce the next acknowledged state. Source lookup, transactions, revision-conflict admission, history insertion, attempt links, retry ledgers, generated-source scrubbing and backup validation retain their current owners. All writes still use the same transaction.

The repository-side revision admission check stays before initial source lookup, preserving error precedence and avoiding a source read for a stale request. Aggregate update policies also retain their revision invariant. Invalid schedules remain errors; an unchanged saved local time/zone retains its recorded instant rather than being recalculated against today's time-zone rules. No domain terminology or new product behavior is introduced.

## Trade-offs

This is an internal DDD seam, not a separate deployable context. Keep the existing shared error/value types and one SQLite authority. Introducing a repository trait with only one Rust adapter would add indirection without a second implementation. Small private model modules localize invariants while the public `Journal` interface remains the behavioral test surface.

## Verification and rollback

First run existing public Practice tests as a green baseline. Add dependency guards that fail while model ownership and the shared schedule policy are absent, then extract the models and update policies without changing public behavioral tests. Run focused and full locked Rust checks, strict Clippy/fmt, TypeScript, relevant architecture/interface regressions and isolated native smoke. The managed push guard performs complete UI/browser verification for the changed architecture guard.

Record measured ownership changes and actual evidence in the domain/status documents. Reconcile this as a no-behavior-change PR with `skip_specs: true`; no delivered product requirement is rewritten. Archive only after verification. Rollback reverts source changes; no journal transformation or schema downgrade is needed.

## Open questions

None. Internal names may change if dependency direction and observable compatibility remain intact.
