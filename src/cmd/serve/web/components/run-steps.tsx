import { h } from "preact";
import { Markdown } from "./markdown.tsx";
import {
  AlertIcon,
  BotIcon,
  InfoIcon,
  TerminalIcon,
  ThinkingIcon,
  WrenchIcon,
} from "./icons.tsx";

export type StepKind = "run" | "message" | "thinking" | "tool" | "error";

/** One row of a run. Times are milliseconds from the start of the run. */
export type Step = {
  key: string;
  at?: number;
  kind: StepKind;
  label?: string;
  summary: string;
  /** Shown when the row is expanded, such as a tool call's input. */
  detail?: string;
  /** Labelled values shown when the row is expanded, such as the settings of a run. */
  fields?: { label: string; value: string }[];
  /** Markdown shown below `fields`, such as the prompt of a run. */
  markdown?: string;
  output?: string;
  error?: boolean;
  duration?: number;
};

/** `<0.1s`, `1.3s`, `57s` or `1m 33s`. */
export function formatDuration(ms: number): string {
  if (ms < 100) {
    return "<0.1s";
  }
  if (ms < 10_000) {
    return `${(ms / 1000).toFixed(1)}s`;
  }
  const seconds = Math.round(ms / 1000);
  return seconds < 60
    ? `${seconds}s`
    : `${Math.floor(seconds / 60)}m ${seconds % 60}s`;
}

function formatOffset(ms: number): string {
  const seconds = Math.floor(ms / 1000);
  const pad = (n: number) => String(n).padStart(2, "0");
  return `+${pad(Math.floor(seconds / 60))}:${pad(seconds % 60)}`;
}

function StepIcon({ step }: { step: Step }) {
  switch (step.kind) {
    case "run":
      return <InfoIcon />;
    case "message":
      return <BotIcon />;
    case "thinking":
      return <ThinkingIcon />;
    case "error":
      return <AlertIcon />;
    case "tool":
      return /bash|shell|command|exec/i.test(step.label ?? "") ? (
        <TerminalIcon />
      ) : (
        <WrenchIcon />
      );
  }
}

/** The steps of a run, one row each, expandable to their full content. The `selected` step is highlighted. */
export function StepList({
  steps,
  running,
  selected,
}: {
  steps: Step[];
  running: boolean;
  selected?: string;
}) {
  return (
    <div class="step-list">
      {steps.map((step) => {
        const head = [
          <span key="at" class="step-at">
            {step.at === undefined ? "" : formatOffset(step.at)}
          </span>,
          <span key="bar" class="step-bar" />,
          <StepIcon key="icon" step={step} />,
          <span key="text" class="step-text">
            {step.label && <span class="step-label">{step.label}</span>}
            {step.kind === "message" ? (
              <Markdown text={step.summary} />
            ) : (
              <span class="step-summary">{step.summary}</span>
            )}
          </span>,
          <span key="duration" class="step-duration">
            {step.duration === undefined ? "" : formatDuration(step.duration)}
          </span>,
        ];
        const classes = `step ${step.kind}${step.error ? " failed" : ""}${step.key === selected ? " selected" : ""}`;
        const id = `step-${step.key}`;
        if (step.kind === "message") {
          return (
            <div key={step.key} id={id} class={classes}>
              <div class="step-head">{head}</div>
            </div>
          );
        }
        return (
          <details key={step.key} id={id} class={classes}>
            <summary class="step-head">{head}</summary>
            <div class="step-body">
              {step.fields ? (
                <div class="markdown step-details">
                  <table>
                    <tbody>
                      {step.fields.map((field) => (
                        <tr key={field.label}>
                          <th>{field.label}</th>
                          <td>{field.value}</td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                  {step.markdown !== undefined && (
                    <Markdown text={step.markdown} />
                  )}
                </div>
              ) : step.kind === "tool" ? (
                <pre>{step.detail}</pre>
              ) : (
                <p>{step.summary}</p>
              )}
              {step.output !== undefined && (
                <pre class="step-output">{step.output}</pre>
              )}
            </div>
          </details>
        );
      })}
      {running && (
        <div class="step pending">
          <div class="step-head">
            <span class="step-at" />
            <span class="step-bar" />
            <span />
            <span class="step-text">Working…</span>
          </div>
        </div>
      )}
    </div>
  );
}
