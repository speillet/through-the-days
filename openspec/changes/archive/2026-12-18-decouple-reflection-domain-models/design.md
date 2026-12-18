# Reflection ownership independent of SQLite

## Confirmed constraints

Legacy thought records keep seven answers, step-specific intensity/next-step rules and explicitly retained prompt provenance. Guided CBT/ACT reflections keep immutable template/date/source identity, bounded registered answer keys, exact lost-reply retry behavior and permanently reserved identities after deletion. Both retain independent authored answers, acknowledged history and sticky first completion times. D-031/D-043's asset contents are unchanged.

On main `8b6c482`, `cbt.rs` has 388 lines and `guided.rs` has 539. Both combine model/update rules with SQLite; `guided.rs` also owns the immutable catalogue and imports the status exposed by legacy CBT. Existing public Journal characterization covers these observable contracts and encrypted recovery.

## Engineering design

Extend the existing Practice-local model directory with:

- `thought_record.rs`: the fixed worksheet, retained prompt values, constructor, validation and acknowledged-update policy;
- `guided.rs`: the versioned reflection, constructor, validation and a concrete update outcome distinguishing an already acknowledged retry from a new revision;
- `reflection_status.rs`: the original three status variants, independent of either aggregate;
- `catalog.rs`: the same six immutable definitions, lookup and compiled-in asset registry.

Keep public exports from `cbt` and `guided` and the root Journal facade. The domain models reference the shared status directly; neither reflection model depends on the other's implementation. The catalogue depends on bounded exercise vocabulary, not a record or storage adapter. No generic lifecycle/answer engine is introduced.

Journal owns initial source validation, transaction/history writes, opaque identity reservation and permanent-deletion rules. It rejects trashed records before delegating domain preparation. The guided model preserves content validation before identity/revision decisions and recognises only the same exact one-revision-behind retry. A new accepted revision is then checked against the identity ledger and source authority before storage; all failures still roll back the transaction. Existing-record updates require no new source lookup. Legacy revision admission remains before source lookup and final content validation. Public error-precedence tests make this ordering observable.

Thought-record prompt updates preserve original step/model/version/quote/saved time for a retained identity while allowing authored prompt wording edits. Reflection completion never reports an action or mutates journal completion. Existing constructors, payloads, errors, and recovery validators remain compatible through the established exports.

## Verification

Run the existing public SQLite suites before extraction. Add a failing architecture guard for independent reflection/catalogue/status ownership, then extract the models and update policies without changing existing behavioral assertions. Add a public characterization of legacy/guided admission precedence and rollback of a failed initial source lookup. Check all eight moved record/enum declarations and assets remain identical.

Run the full locked Rust workspace, strict Clippy/fmt, TypeScript, full managed UI/browser guard, signed debug build and isolated native smoke. Record actual before/after ownership and evidence. Keep schema 14, main product specifications, prompts, content and native contracts unchanged. Final reconciliation uses `skip_specs: true`; rollback reverts source changes only.

## Trade-offs and open questions

Keep the existing shared value/error types and one SQLite authority. A concrete guided update result conveys retry-versus-write semantics without exposing persistence to a model or inventing a general repository framework. No product decision needs reopening.
