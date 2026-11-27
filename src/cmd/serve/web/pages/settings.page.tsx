import { h } from "preact";
import { useEffect, useState } from "preact/hooks";
import { getConfig, saveConfig } from "../api.ts";
import { AppLayout, PageHeader } from "../components/app-layout.tsx";
import { SettingsIcon } from "../components/icons.tsx";

export function SettingsPage() {
  const [config, setConfig] = useState("");
  const [error, setError] = useState<string>();
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    getConfig()
      .then(setConfig)
      .catch((e: Error) => setError(e.message));
  }, []);

  function save() {
    setError(undefined);
    setSaving(true);
    saveConfig(config)
      .then(setConfig)
      .catch((e: Error) => setError(e.message))
      .finally(() => setSaving(false));
  }

  return (
    <AppLayout>
      <PageHeader icon={<SettingsIcon />} title="Settings">
        <div class="page-header-actions">
          <button
            class="button primary"
            type="button"
            disabled={saving}
            onClick={save}
          >
            {saving ? "Saving…" : "Save"}
          </button>
        </div>
      </PageHeader>
      <div class="settings-body">
        {error && <p class="banner error">{error}</p>}
        <textarea
          class="settings-config"
          spellcheck={false}
          value={config}
          onInput={(e) => setConfig(e.currentTarget.value)}
        />
      </div>
    </AppLayout>
  );
}
