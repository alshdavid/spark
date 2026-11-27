import { h } from "preact";
import type { RunStatus } from "../api.ts";
import { formatDuration } from "./run-steps.tsx";

/** Where a task is: waiting, running, or how it ended. */
export type TaskState = "todo" | "running" | RunStatus;

export type Task = {
  id: string;
  /** Where the row links to. */
  href: string;
  title: string;
  state: TaskState;
  /** Milliseconds since the epoch. */
  startedAt: number;
  /** How long a settled run took, in milliseconds. */
  duration?: number;
};

const TIME_FORMAT: Intl.DateTimeFormatOptions = {
  month: "short",
  day: "numeric",
  hour: "2-digit",
  minute: "2-digit",
};

/** Tasks one per row, each with a dot showing its state, linking to its run. */
export function TaskList({ tasks }: { tasks: Task[] }) {
  if (tasks.length === 0) {
    return <p class="task-list-empty">No tasks</p>;
  }
  return (
    <ul class="task-list">
      {tasks.map((task) => (
        <li key={task.id}>
          <a class="task-row" href={task.href}>
            <span class={`task-dot ${task.state}`} title={task.state} />
            <span
              class="task-time"
              title={new Date(task.startedAt).toLocaleString()}
            >
              {new Date(task.startedAt).toLocaleString(undefined, TIME_FORMAT)}
            </span>
            <span class="task-title">{task.title}</span>
            {task.duration !== undefined && (
              <span class="task-duration">{formatDuration(task.duration)}</span>
            )}
          </a>
        </li>
      ))}
    </ul>
  );
}
