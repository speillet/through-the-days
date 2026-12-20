import { TAB_STOP } from "../../components/keyboard";
import { Button } from "../../components/Button";
import { resolveTag, sortedTags } from "../../domain/tags";
import { useTags } from "./useTags";

export function TagFilter({
  value,
  onChange,
}: {
  value?: string | null;
  onChange(id: string | null): void;
}) {
  const { library, error, reload } = useTags();
  return (
    <label>
      Tag filter
      <select
        tabIndex={TAB_STOP}
        value={value ?? ""}
        disabled={!library}
        onChange={(e) => onChange(e.target.value || null)}
      >
        <option value="">All tags</option>
        {value &&
        !library?.tags.some((tag) => tag.id === value && !tag.mergedInto) ? (
          <option value={value}>
            {library && resolveTag(library, value)?.name
              ? `${resolveTag(library, value)?.name} (merged tag)`
              : "Previously selected tag"}
          </option>
        ) : null}
        {library
          ? sortedTags(library).map((tag) => (
              <option key={tag.id} value={tag.id}>
                {tag.favourite ? "★ " : ""}
                {tag.name}
              </option>
            ))
          : null}
      </select>
      {error ? (
        <span role="alert">
          {error}
          <Button onClick={() => void reload()}>Reload tags</Button>
        </span>
      ) : null}
    </label>
  );
}
