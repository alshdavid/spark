import { h } from "preact";
import type { RunStatus } from "../api.ts";
import { CircleCheckIcon, CircleXIcon, LoaderIcon } from "./icons.tsx";

const LABELS = {
  running: "Running",
  completed: "Completed",
  failed: "Failed",
  aborted: "Aborted",
};

/** Pill showing how a run is going or how it ended. */
export function StatusBadge({ status }: { status: RunStatus | "running" }) {
  return (
    <span class={`status-badge ${status}`}>
      {status === "running" ? (
        <LoaderIcon />
      ) : status === "completed" ? (
        <CircleCheckIcon />
      ) : (
        <CircleXIcon />
      )}
      {LABELS[status]}
    </span>
  );
}
