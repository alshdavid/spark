import { h } from "preact";
import { useEffect, useState } from "preact/hooks";
import { useRouteParams } from "@alshdavid/rx";
import { AppLayout, PageHeader } from "../components/app-layout.tsx";
import { RecipeIcon, XIcon } from "../components/icons.tsx";
import {
  createRecipe,
  getRecipe,
  listHarnesses,
  listSkills,
  listSystemPrompts,
  THINKING_LEVELS,
  updateRecipe,
} from "../api.ts";
import type {
  Harness,
  NewRecipe,
  Recipe,
  Skill,
  SystemPrompt,
  ThinkingLevel,
} from "../api.ts";

export function RecipeNewPage() {
  return (
    <RecipeForm
      title="New Recipe"
      save={async (recipe) => {
        await createRecipe(recipe);
        navigation.navigate("/recipes");
      }}
    />
  );
}

export function RecipePage() {
  const { id } = useRouteParams();
  const [recipe, setRecipe] = useState<Recipe>();
  const [error, setError] = useState<string>();

  useEffect(() => {
    getRecipe(id)
      .then(setRecipe)
      .catch((e: Error) => setError(e.message));
  }, [id]);

  return (
    <RecipeForm
      key={recipe?.id}
      title={recipe?.name ?? "Recipe"}
      runHref={`/recipes/${id}/run`}
      initial={recipe}
      ready={recipe !== undefined}
      loadError={error}
      save={async (fields) => {
        await updateRecipe(id, fields);
        navigation.navigate("/recipes");
      }}
    />
  );
}

function modelValue(
  harness: Harness,
  model: Harness["models"][number],
): string {
  return harness.kind === "pi" && model.provider
    ? `${model.provider}/${model.id}`
    : model.id;
}

/**
 * The recipe's fields, filled from `initial`, with Run Once (given `runHref`), Cancel and Save
 * (calling `save`) in the header.
 */
function RecipeForm({
  title,
  runHref,
  initial,
  ready = true,
  loadError,
  save,
}: {
  title: string;
  runHref?: string;
  initial?: Recipe;
  ready?: boolean;
  loadError?: string;
  save: (recipe: NewRecipe) => Promise<void>;
}) {
  const initialSystemPrompt = initial?.system_prompt ?? undefined;
  const [harnesses, setHarnesses] = useState<Harness[]>();
  const [harnessName, setHarnessName] = useState(initial?.harness ?? "");
  const [model, setModel] = useState(initial?.model ?? "");
  const [thinkingLevel, setThinkingLevel] = useState<ThinkingLevel | "">(
    (initial?.thinking_level as ThinkingLevel | null) ?? "",
  );
  const [systemPrompt, setSystemPrompt] = useState(
    initialSystemPrompt && "content" in initialSystemPrompt
      ? initialSystemPrompt.content
      : "",
  );
  const [presets, setPresets] = useState<SystemPrompt[]>([]);
  const [presetId, setPresetId] = useState(
    initialSystemPrompt && "id" in initialSystemPrompt
      ? initialSystemPrompt.id
      : "",
  );
  const [systemPromptMode, setSystemPromptMode] = useState<
    "default" | "custom" | "preset"
  >(
    initialSystemPrompt === undefined
      ? "default"
      : "content" in initialSystemPrompt
        ? "custom"
        : "preset",
  );
  const [replaceSystemPrompt, setReplaceSystemPrompt] = useState(
    initial?.system_prompt_try_replace ?? false,
  );
  const [skills, setSkills] = useState<Skill[]>([]);
  const [skillIds, setSkillIds] = useState<string[]>(
    initial?.skills.flatMap((skill) => ("id" in skill ? [skill.id] : [])) ?? [],
  );
  // Skills given inline through the API have no control here, so they are saved unchanged.
  const inlineSkills =
    initial?.skills.filter((skill) => !("id" in skill)) ?? [];
  const [name, setName] = useState(initial?.name ?? "");
  const [prompt, setPrompt] = useState(initial?.prompt ?? "");
  const [submitting, setSubmitting] = useState(false);
  const [error, setError] = useState<string>();

  useEffect(() => {
    listHarnesses()
      .then((loaded) => {
        setHarnesses(loaded);
        setHarnessName((current) => current || (loaded[0]?.name ?? ""));
      })
      .catch((e: Error) => setError(e.message));
    listSystemPrompts()
      .then(setPresets)
      .catch((e: Error) => setError(e.message));
    listSkills()
      .then(setSkills)
      .catch((e: Error) => setError(e.message));
  }, []);

  const harness = harnesses?.find((item) => item.name === harnessName);
  const selectedModel = harness?.models.find(
    (m) => modelValue(harness, m) === model,
  );
  const preset = presets.find((item) => item.id === presetId);
  const availableSkills = skills.filter(
    (skill) => !skillIds.includes(skill.id),
  );
  const thinkingLevels = selectedModel?.thinkingLevels.length
    ? selectedModel.thinkingLevels
    : THINKING_LEVELS;

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    const request: NewRecipe = {
      name,
      harness: harnessName,
      prompt,
      model: model || undefined,
      thinking_level: thinkingLevel || undefined,
      system_prompt:
        systemPromptMode === "preset" && preset
          ? { id: preset.id }
          : systemPromptMode === "custom"
            ? { content: systemPrompt }
            : undefined,
      system_prompt_try_replace:
        systemPromptMode !== "default" && replaceSystemPrompt,
      skills: [...skillIds.map((id) => ({ id })), ...inlineSkills],
    };
    setSubmitting(true);
    try {
      await save(request);
    } catch (e) {
      setError((e as Error).message);
      setSubmitting(false);
    }
  }

  return (
    <AppLayout>
      <PageHeader icon={<RecipeIcon />} title={title}>
        <div class="page-header-actions">
          {runHref && (
            <a class="button" href={runHref}>
              Run Once
            </a>
          )}
          <a class="button" href="/recipes">
            Cancel
          </a>
          <button
            class="button primary"
            type="submit"
            form="recipe-form"
            disabled={submitting || !ready || !harness}
          >
            {submitting ? "Saving…" : "Save"}
          </button>
        </div>
      </PageHeader>
      <form id="recipe-form" class="page-new-task" onSubmit={submit}>
        {(error ?? loadError) && (
          <p class="banner error">{error ?? loadError}</p>
        )}
        <div class="new-task-editor">
          <div class="new-task-prompt">
            <input
              class="new-task-title"
              aria-label="Name"
              required
              placeholder="Name"
              value={name}
              onInput={(e) => setName(e.currentTarget.value)}
            />
            <textarea
              id="prompt"
              aria-label="Prompt"
              required
              placeholder="Describe the task..."
              value={prompt}
              onInput={(e) => setPrompt(e.currentTarget.value)}
            />
          </div>
          <aside class="new-task-options">
            <label class="new-task-label" for="harness">
              Harness
            </label>
            <select
              id="harness"
              value={harnessName}
              disabled={!harnesses}
              onChange={(e) => {
                setHarnessName(e.currentTarget.value);
                setModel("");
                setThinkingLevel("");
              }}
            >
              {harnesses?.map((item) => (
                <option key={item.name} value={item.name}>
                  {item.name}
                </option>
              ))}
            </select>
            <label class="new-task-label" for="model">
              Model
            </label>
            <input
              id="model"
              list="models"
              placeholder="Harness default"
              value={model}
              onInput={(e) => {
                setModel(e.currentTarget.value);
                setThinkingLevel("");
              }}
            />
            <datalist id="models">
              {harness?.models.map((m) => (
                <option
                  key={modelValue(harness, m)}
                  value={modelValue(harness, m)}
                >
                  {m.name}
                </option>
              ))}
            </datalist>
            <label class="new-task-label" for="thinking-level">
              Thinking level
            </label>
            <select
              id="thinking-level"
              value={thinkingLevel}
              onChange={(e) =>
                setThinkingLevel(e.currentTarget.value as ThinkingLevel | "")
              }
            >
              <option value="">Harness default</option>
              {thinkingLevels.map((level) => (
                <option key={level} value={level}>
                  {level}
                </option>
              ))}
            </select>
            <label class="new-task-label" for="system-prompt">
              System prompt
            </label>
            <select
              id="system-prompt"
              value={systemPromptMode}
              onChange={(e) =>
                setSystemPromptMode(
                  e.currentTarget.value as "default" | "custom" | "preset",
                )
              }
            >
              <option value="default">Harness default</option>
              <option value="custom">Custom</option>
              <option value="preset" disabled={presets.length === 0}>
                Preset
              </option>
            </select>
            {systemPromptMode === "custom" && (
              <textarea
                rows={5}
                required
                placeholder="System prompt"
                value={systemPrompt}
                onInput={(e) => setSystemPrompt(e.currentTarget.value)}
              />
            )}
            {systemPromptMode === "preset" && (
              <select
                required
                value={presetId}
                onChange={(e) => setPresetId(e.currentTarget.value)}
              >
                <option value="">Select a preset…</option>
                {presets.map((item) => (
                  <option key={item.id} value={item.id}>
                    {item.name}
                  </option>
                ))}
              </select>
            )}
            {systemPromptMode !== "default" && (
              <label class="new-task-checkbox">
                <input
                  type="checkbox"
                  checked={replaceSystemPrompt}
                  onChange={(e) =>
                    setReplaceSystemPrompt(e.currentTarget.checked)
                  }
                />
                <span>Try to replace the harness system prompt</span>
              </label>
            )}
            <label class="new-task-label" for="skills">
              Skills
            </label>
            {skillIds.length > 0 && (
              <div class="skill-chips">
                {skillIds.map((id) => (
                  <span key={id} class="chip">
                    {skills.find((skill) => skill.id === id)?.name ?? id}
                    <button
                      type="button"
                      title="Remove skill"
                      onClick={() =>
                        setSkillIds(skillIds.filter((other) => other !== id))
                      }
                    >
                      <XIcon />
                    </button>
                  </span>
                ))}
              </div>
            )}
            <select
              id="skills"
              value=""
              disabled={availableSkills.length === 0}
              onChange={(e) =>
                setSkillIds([...skillIds, e.currentTarget.value])
              }
            >
              <option value="">
                {skills.length === 0 ? "No saved skills" : "Add skill…"}
              </option>
              {availableSkills.map((skill) => (
                <option key={skill.id} value={skill.id}>
                  {skill.name}
                </option>
              ))}
            </select>
          </aside>
        </div>
      </form>
    </AppLayout>
  );
}
