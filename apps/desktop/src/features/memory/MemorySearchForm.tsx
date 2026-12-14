import type { MemoryQuery } from "@through-the-days/contracts";
import { Button } from "../../components/Button";
import { TAB_STOP } from "../../components/keyboard";
import { FIRST_JOURNAL_DATE, LAST_JOURNAL_DATE } from "../../domain/dates";
export function MemorySearchForm({
  query,
  busy,
  onChange,
  onSearch,
}: {
  query: MemoryQuery;
  busy: boolean;
  onChange(query: MemoryQuery): void;
  onSearch(query: MemoryQuery): unknown;
}) {
  return (
    <form
      className="memory-search"
      onSubmit={(event) => {
        event.preventDefault();
        void onSearch(query);
      }}
    >
      <label className="memory-search__words">
        Words to find
        <input
          type="search"
          value={query.text}
          tabIndex={TAB_STOP}
          disabled={busy}
          onChange={(event) => onChange({ ...query, text: event.target.value })}
        />
      </label>
      <div className="memory-search__range">
        <label>
          From
          <input
            type="date"
            min={FIRST_JOURNAL_DATE}
            max={LAST_JOURNAL_DATE}
            tabIndex={TAB_STOP}
            value={query.from}
            disabled={busy}
            onChange={(event) =>
              onChange({ ...query, from: event.target.value })
            }
          />
        </label>
        <label>
          To
          <input
            type="date"
            min={FIRST_JOURNAL_DATE}
            max={LAST_JOURNAL_DATE}
            tabIndex={TAB_STOP}
            value={query.to}
            disabled={busy}
            onChange={(event) => onChange({ ...query, to: event.target.value })}
          />
        </label>
        <label>
          Entries
          <select
            value={query.slot ?? ""}
            tabIndex={TAB_STOP}
            disabled={busy}
            onChange={(event) =>
              onChange({
                ...query,
                slot: (event.target.value || null) as MemoryQuery["slot"],
              })
            }
          >
            <option value="">Morning and Evening</option>
            <option value="morning">Morning</option>
            <option value="evening">Evening</option>
          </select>
        </label>
        <Button
          type="submit"
          variant="primary"
          busy={busy}
          disabled={!query.text.trim()}
        >
          Find passages
        </Button>
      </div>
      <p className="reading-meta">
        Local search in saved entries included in insights. Use words or
        phrases; results preserve the original language.
      </p>
    </form>
  );
}
