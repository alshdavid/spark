import { Fragment, h } from "preact";
import { useEffect, useRef, useState } from "preact/hooks";
import { useRouteParams } from "@alshdavid/rx";
import {
  createWorkflow,
  deleteWorkflow,
  getWorkflow,
  getWorkflowRun,
  triggerWebhook,
  updateWorkflow,
} from "../api.ts";
import type {
  NewWorkflow,
  Workflow,
  WorkflowRun,
  WorkflowRunLog as LogLine,
} from "../api.ts";
import { AppLayout, PageHeader } from "../components/app-layout.tsx";
import { WorkflowIcon } from "../components/icons.tsx";
import { WorkflowGraph } from "../components/workflow-graph.tsx";
import type { WorkflowGraphContent } from "../components/workflow-graph.tsx";
import { WorkflowRunLog } from "../components/workflow-run-log.tsx";

export function WorkflowNewPage() {
  return (
    <WorkflowForm
      title="New Workflow"
      save={async (workflow) => {
        const created = await createWorkflow(workflow);
        navigation.navigate(`/workflows/${created.id}`);
      }}
    />
  );
}

export function WorkflowPage() {
  const { id } = useRouteParams();
  const [workflow, setWorkflow] = useState<Workflow>();
  const [error, setError] = useState<string>();

  useEffect(() => {
    getWorkflow(id)
      .then(setWorkflow)
      .catch((e: Error) => setError(e.message));
  }, [id]);

  async function remove() {
    if (!confirm(`Delete the workflow "${workflow?.name ?? id}"?`)) {
      return;
    }
    try {
      await deleteWorkflow(id);
      navigation.navigate("/workflows");
    } catch (e) {
      setError((e as Error).message);
    }
  }

  return (
    <WorkflowForm
      key={workflow?.id}
      title={workflow?.name ?? "Workflow"}
      initial={workflow}
      ready={workflow !== undefined}
      loadError={error}
      remove={remove}
      save={async (fields) => setWorkflow(await updateWorkflow(id, fields))}
    />
  );
}

/**
 * The workflow's graph and name, filled from `initial`, with Delete (given `remove`), Cancel and
 * Save (calling `save`) in the header.
 */
function WorkflowForm({
  title,
  initial,
  ready = true,
  loadError,
  remove,
  save,
}: {
  title: string;
  initial?: Workflow;
  ready?: boolean;
  loadError?: string;
  remove?: () => void;
  save: (workflow: NewWorkflow) => Promise<void>;
}) {
  const [name, setName] = useState(initial?.name ?? "");
  const [submitting, setSubmitting] = useState(false);
  const [error, setError] = useState<string>();
  const reader = useRef<() => WorkflowGraphContent>(undefined);
  const titles = useRef<(id: number) => string | undefined>(undefined);
  const [webhookBody, setWebhookBody] = useState("");
  const [triggering, setTriggering] = useState(false);
  const [triggered, setTriggered] = useState<
    { runId: string } | { error: string }
  >();
  const [activeNodes, setActiveNodes] = useState<ReadonlySet<number>>();
  const [run, setRun] = useState<{
    status: WorkflowRun["status"];
    logs: LogLine[];
  }>();
  const watchedRunId =
    triggered && "runId" in triggered ? triggered.runId : undefined;

  // Polls the run for its new log lines and running nodes until it finishes.
  useEffect(() => {
    const runId = watchedRunId;
    if (!runId) return;
    let lastSeq = 0;
    let timer: ReturnType<typeof setTimeout> | undefined;
    let stopped = false;
    const poll = async () => {
      try {
        const polled = await getWorkflowRun(runId, lastSeq);
        if (stopped) return;
        lastSeq = polled.logs.at(-1)?.seq ?? lastSeq;
        setRun((previous) => ({
          status: polled.status,
          logs: [...(previous?.logs ?? []), ...polled.logs],
        }));
        setActiveNodes(new Set(polled.running_nodes));
        if (polled.status === "running") {
          timer = setTimeout(poll, 1000);
        }
      } catch (e) {
        console.error("Unable to read the workflow run", e);
        if (!stopped) setActiveNodes(undefined);
      }
    };
    poll();
    return () => {
      stopped = true;
      clearTimeout(timer);
      setActiveNodes(undefined);
      setRun(undefined);
    };
  }, [watchedRunId]);

  async function trigger(token: string) {
    setTriggering(true);
    setTriggered(undefined);
    try {
      setTriggered({ runId: await triggerWebhook(token, webhookBody) });
    } catch (e) {
      setTriggered({ error: (e as Error).message });
    } finally {
      setTriggering(false);
    }
  }

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    await saveNow();
  }

  async function saveNow() {
    if (!reader.current || submitting) return;
    setSubmitting(true);
    setError(undefined);
    try {
      await save({ name, ...reader.current() });
    } catch (e) {
      setError((e as Error).message);
    } finally {
      setSubmitting(false);
    }
  }

  // Saves on Ctrl+S and Cmd+S, which the browser would otherwise treat as a page save
  const saveRef = useRef(saveNow);
  saveRef.current = saveNow;
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (
        !(event.ctrlKey || event.metaKey) ||
        event.key.toLowerCase() !== "s"
      ) {
        return;
      }
      event.preventDefault();
      saveRef.current();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  return (
    <AppLayout>
      <PageHeader icon={<WorkflowIcon />} title={title}>
        <div class="page-header-actions">
          {remove && (
            <button
              class="button danger"
              type="button"
              disabled={!ready}
              onClick={remove}
            >
              Delete
            </button>
          )}
          <a class="button" href="/workflows">
            Cancel
          </a>
          <button
            class="button primary"
            type="submit"
            form="workflow-form"
            disabled={submitting || !ready}
          >
            {submitting ? "Saving…" : "Save"}
          </button>
        </div>
      </PageHeader>
      <div class="workflow-editor">
        <div class="workflow-main">
          {ready ? (
            <WorkflowGraph
              initial={initial}
              active={activeNodes}
              reader={reader}
              titles={titles}
            />
          ) : (
            <div class="workflow-graph" />
          )}
          {run && (
            <WorkflowRunLog
              status={run.status}
              logs={run.logs}
              titles={titles}
            />
          )}
        </div>
        <form id="workflow-form" class="workflow-sidebar" onSubmit={submit}>
          {(error ?? loadError) && (
            <p class="banner error">{error ?? loadError}</p>
          )}
          <label class="workflow-sidebar-label" for="workflow-name">
            Name
          </label>
          <input
            id="workflow-name"
            required
            placeholder="my-workflow"
            value={name}
            onInput={(e) => setName(e.currentTarget.value)}
          />
          {initial && (
            <>
              <label class="workflow-sidebar-label" for="workflow-webhook">
                Webhook URL
              </label>
              <input
                id="workflow-webhook"
                readOnly
                value={`${location.origin}/api/webhooks/${initial.webhook_token}`}
                onFocus={(e) => e.currentTarget.select()}
              />
              <label class="workflow-sidebar-label" for="workflow-webhook-body">
                Webhook body
              </label>
              <textarea
                id="workflow-webhook-body"
                class="workflow-webhook-body"
                rows={8}
                spellcheck={false}
                placeholder='{ "hello": "world" }'
                value={webhookBody}
                onInput={(e) => setWebhookBody(e.currentTarget.value)}
              />
              <button
                class="button"
                type="button"
                disabled={triggering}
                onClick={() => trigger(initial.webhook_token)}
              >
                {triggering ? "Triggering…" : "Trigger webhook"}
              </button>
              {triggered &&
                ("runId" in triggered ? (
                  <p class="workflow-webhook-result">
                    Started workflow run {triggered.runId}
                  </p>
                ) : (
                  <p class="banner error">{triggered.error}</p>
                ))}
            </>
          )}
        </form>
      </div>
    </AppLayout>
  );
}
