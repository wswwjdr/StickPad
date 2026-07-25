import { useCallback, useEffect, useState } from "react";
import { getConfig, resetSettings, saveSettings } from "../api/config";
import type { AppConfig, SaveSettingsInput } from "../types";

const DEFAULT_CONFIG: AppConfig = {
  max_items: 20,
  window_width: 360,
  window_height: 480,
  window_opacity: 0.92,
  dock_opacity: 0.55,
  theme: "paper",
};

export function useAppConfig() {
  const [config, setConfig] = useState<AppConfig>(DEFAULT_CONFIG);
  const [loading, setLoading] = useState(true);

  const reload = useCallback(async () => {
    const updated = await getConfig();
    setConfig(updated);
    return updated;
  }, []);

  useEffect(() => {
    void reload().finally(() => setLoading(false));
  }, [reload]);

  const save = useCallback(async (input: SaveSettingsInput) => {
    const updated = await saveSettings(input);
    setConfig(updated);
    return updated;
  }, []);

  const reset = useCallback(async () => {
    const updated = await resetSettings();
    setConfig(updated);
    return updated;
  }, []);

  return { config, loading, save, reset, reload };
}
