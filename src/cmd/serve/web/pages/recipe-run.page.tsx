import { h } from "preact";
import { useEffect, useState } from "preact/hooks";
import { useRouteParams } from "@alshdavid/rx";
import { getRecipe, runRecipe } from "../api.ts";
import type { Recipe } from "../api.ts";
import { AppLayout, PageHeader } from "../components/app-layout.tsx";
import { RecipeIcon } from "../components/icons.tsx";
import {
  MetadataFields,
  metadataRecord,
} from "../components/metadata-fields.tsx";
import type { MetadataRow } from "../components/metadata-fields.tsx";

export function RecipeRunPage() {
  const { id } = useRouteParams();
  const [recipe, setRecipe] = useState<Recipe>();
  const [prompt, setPrompt] = useState("");
  const [metadata, setMetadata] = useState<MetadataRow[]>([]);
  const [concurrencyKey, setConcurrencyKey] = useState("");
  const [submitting, setSubmitting] = useState(false);
  const [error, setError] = useState<string>();

  useEffect(() => {
    getRecipe(id)
      .then((loaded) => {
        setRecipe(loaded);
        setPrompt(loaded.prompt);
      })
      .catch((e: Error) => setError(e.message));
  }, [id]);

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    if (!recipe) {
      return;
    }
    setSubmitting(true);
    try {
      const runId = await runRecipe(id, {
        prompt: prompt === recipe.prompt ? undefined : prompt,
        metadata: metadataRecord(metadata),
        concurrency_key: concurrencyKey.trim() || undefined,
      });
      navigation.navigate(`/prompt/${runId}`);
    } catch (e) {
      setError((e as Error).message);
      setSubmitting(false);
    }
  }

  return (
    <AppLayout>
      <PageHeader
        icon={<RecipeIcon />}
        title={recipe ? `Run ${recipe.name}` : "Run Recipe"}
      >
        <div class="page-header-actions">
          <a class="button" href={`/recipes/${id}`}>
            Cancel
          </a>
          <button
            class="button primary"
            type="submit"
            form="recipe-run-form"
            disabled={submitting || !recipe}
          >
            {submitting ? "Starting…" : "Run"}
          </button>
        </div>
      </PageHeader>
      <form id="recipe-run-form" class="page-new-task" onSubmit={submit}>
        {error && <p class="banner error">{error}</p>}
        <div class="new-task-editor">
          <div class="new-task-prompt">
            <textarea
              aria-label="Prompt"
              required
              placeholder="Describe the task..."
              value={prompt}
              onInput={(e) => setPrompt(e.currentTarget.value)}
            />
          </div>
          <aside class="new-task-options">
            <label class="new-task-label" for="concurrency-key">
              Concurrency key
            </label>
            <input
              id="concurrency-key"
              placeholder="None"
              title="Running tasks with the same key are cancelled when this one starts"
              value={concurrencyKey}
              onInput={(e) => setConcurrencyKey(e.currentTarget.value)}
            />
            <label class="new-task-label">Metadata</label>
            <MetadataFields rows={metadata} onChange={setMetadata} />
          </aside>
        </div>
      </form>
    </AppLayout>
  );
}
