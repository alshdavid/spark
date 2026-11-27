import { h } from "preact";
import { XIcon } from "./icons.tsx";

export type MetadataRow = [key: string, value: string];

/** Editable key/value rows with a button to add another. */
export function MetadataFields({
  rows,
  onChange,
}: {
  rows: MetadataRow[];
  onChange: (rows: MetadataRow[]) => void;
}) {
  function update(index: number, row: MetadataRow) {
    onChange(rows.map((other, i) => (i === index ? row : other)));
  }

  return (
    <div class="metadata-fields">
      {rows.map(([key, value], index) => (
        <div key={index} class="metadata-row">
          <input
            aria-label="Metadata key"
            placeholder="Key"
            value={key}
            onInput={(e) => update(index, [e.currentTarget.value, value])}
          />
          <input
            aria-label="Metadata value"
            placeholder="Value"
            value={value}
            onInput={(e) => update(index, [key, e.currentTarget.value])}
          />
          <button
            type="button"
            title="Remove metadata"
            onClick={() => onChange(rows.filter((_, i) => i !== index))}
          >
            <XIcon />
          </button>
        </div>
      ))}
      <button
        type="button"
        class="button metadata-add"
        onClick={() => onChange([...rows, ["", ""]])}
      >
        Add metadata
      </button>
    </div>
  );
}

/** The rows with a key as an object, the last row winning a repeated key, or `undefined` if none have one. */
export function metadataRecord(
  rows: MetadataRow[],
): Record<string, string> | undefined {
  const entries = rows
    .map(([key, value]): MetadataRow => [key.trim(), value])
    .filter(([key]) => key);
  return entries.length ? Object.fromEntries(entries) : undefined;
}
