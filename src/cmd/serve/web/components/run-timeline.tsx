import { h } from "preact";
import { formatDuration } from "./run-steps.tsx";

/**
 * A stretch of a run, in milliseconds from its start. `text` marks model turns that wrote a reply.
 * `waiting` is the time before a model turn starts streaming and does not count as busy. A `turn`
 * runs from when the model is asked until the next turn is asked or the run ends.
 */
export type Span = {
  lane: "model" | "tools" | "turns";
  start: number;
  end: number;
  kind: "text" | "tool" | "waiting" | "turn";
  /** Key of the step the span belongs to. */
  step?: string;
};

const TICK_SECONDS = [1, 2, 5, 10, 15, 30, 60, 120, 300, 600, 900, 1800, 3600];

function tickLabel(seconds: number): string {
  const minutes = Math.floor(seconds / 60);
  const rest = seconds % 60;
  if (minutes === 0) {
    return `${rest}s`;
  }
  return rest === 0 ? `${minutes}m` : `${minutes}m ${rest}s`;
}

/**
 * Model and tool activity of a run laid out over its `total` duration in milliseconds. Clicking a
 * span calls `onSelect` with its step.
 */
export function RunTimeline({
  spans,
  total,
  onSelect,
}: {
  spans: Span[];
  total: number;
  onSelect: (step: string) => void;
}) {
  const length = Math.max(total, 1);
  const step = TICK_SECONDS.find((s) => length / 1000 / s <= 5) ?? 3600;
  const ticks = [];
  for (let s = 0; s * 1000 <= length; s += step) {
    ticks.push(s);
  }
  const lanes = [
    { lane: "model", label: "Model" },
    { lane: "tools", label: "Tools" },
    { lane: "turns", label: "Turns" },
  ] as const;

  return (
    <div class="run-timeline">
      <div class="run-timeline-axis">
        {ticks.map((s) => (
          <span key={s} style={{ left: `${((s * 1000) / length) * 100}%` }}>
            {tickLabel(s)}
          </span>
        ))}
      </div>
      {lanes.map(({ lane, label }) => {
        const laneSpans = spans.filter((span) => span.lane === lane);
        const busy = laneSpans
          .filter((span) => span.kind !== "waiting")
          .reduce((sum, span) => sum + span.end - span.start, 0);
        return (
          <div key={lane} class="run-timeline-lane">
            <span class="run-timeline-label">{label}</span>
            <span class="run-timeline-total">
              {lane === "turns" ? laneSpans.length : formatDuration(busy)}
            </span>
            <div class="run-timeline-track">
              {laneSpans.map((span, index) => {
                const step = span.step;
                const name =
                  span.kind === "waiting"
                    ? "Waiting"
                    : span.kind === "turn"
                      ? `Turn ${index + 1}`
                      : label;
                return (
                  <span
                    key={index}
                    class={`run-timeline-span ${lane} ${span.kind}${step === undefined ? "" : " linked"}`}
                    style={{
                      left: `${(span.start / length) * 100}%`,
                      width: `${((span.end - span.start) / length) * 100}%`,
                    }}
                    title={`${name} ${formatDuration(span.end - span.start)}`}
                    onClick={
                      step === undefined ? undefined : () => onSelect(step)
                    }
                  />
                );
              })}
            </div>
          </div>
        );
      })}
    </div>
  );
}
