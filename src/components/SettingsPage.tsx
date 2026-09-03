import { ask, open, save } from "@tauri-apps/plugin-dialog";
import { useEffect, useState } from "react";
import { exportData, importData } from "../api/backup";
import type { AppConfig, SaveSettingsInput } from "../types";

const WIDTH_MIN = 280;
const WIDTH_MAX = 600;
const HEIGHT_MIN = 360;
const HEIGHT_MAX = 800;
const OPACITY_MIN = 0;
const OPACITY_MAX = 1;
const MAX_ITEMS_MIN = 5;
const MAX_ITEMS_MAX = 100;

const BACKUP_FILTER = {
  name: "StickPad 备份",
  extensions: ["stickpad.json", "json"],
};

function formatBackupFilename(): string {
  const now = new Date();
  const pad = (value: number) => String(value).padStart(2, "0");
  const stamp = [
    now.getFullYear(),
    pad(now.getMonth() + 1),
    pad(now.getDate()),
  ].join("") + "-" + [pad(now.getHours()), pad(now.getMinutes()), pad(now.getSeconds())].join("");
  return `stickpad-backup-${stamp}.stickpad.json`;
}

interface SettingsPageProps {
  config: AppConfig;
  onSave: (input: SaveSettingsInput) => Promise<AppConfig>;
  onReset: () => Promise<AppConfig>;
  onBack: () => void;
  onImported: () => Promise<void>;
  onOpacityPreview: (opacity: number) => void;
  onDockOpacityPreview: (opacity: number) => void;
  dockPreviewActive: boolean;
}

export function SettingsPage({
  config,
  onSave,
  onReset,
  onBack,
  onImported,
  onOpacityPreview,
  onDockOpacityPreview,
  dockPreviewActive,
}: SettingsPageProps) {
  const [width, setWidth] = useState(config.window_width);
  const [height, setHeight] = useState(config.window_height);
  const [opacity, setOpacity] = useState(config.window_opacity);
  const [dockOpacity, setDockOpacity] = useState(config.dock_opacity);
  const [maxItems, setMaxItems] = useState(config.max_items);
  const [saving, setSaving] = useState(false);
  const [resetting, setResetting] = useState(false);
  const [exporting, setExporting] = useState(false);
  const [importing, setImporting] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [message, setMessage] = useState<string | null>(null);

  useEffect(() => {
    setWidth(config.window_width);
    setHeight(config.window_height);
    setOpacity(config.window_opacity);
    setDockOpacity(config.dock_opacity);
    setMaxItems(config.max_items);
  }, [config]);

  const buildInput = (): SaveSettingsInput => ({
    window_width: width,
    window_height: height,
    window_opacity: opacity,
    dock_opacity: dockOpacity,
    max_items: maxItems,
    theme: config.theme,
  });

  const handleSave = async () => {
    setSaving(true);
    setError(null);
    setMessage(null);
    try {
      await onSave(buildInput());
      onBack();
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setSaving(false);
    }
  };

  const handleReset = async () => {
    setResetting(true);
    setError(null);
    setMessage(null);
    try {
      const defaults = await onReset();
      setWidth(defaults.window_width);
      setHeight(defaults.window_height);
      setOpacity(defaults.window_opacity);
      setDockOpacity(defaults.dock_opacity);
      setMaxItems(defaults.max_items);
      onOpacityPreview(defaults.window_opacity);
      onDockOpacityPreview(defaults.dock_opacity);
      onBack();
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setResetting(false);
    }
  };

  const handleExport = async () => {
    setExporting(true);
    setError(null);
    setMessage(null);
    try {
      const filePath = await save({
        defaultPath: formatBackupFilename(),
        filters: [BACKUP_FILTER],
      });
      if (!filePath) {
        return;
      }
      await exportData(filePath);
      setMessage(`已导出至 ${filePath}`);
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setExporting(false);
    }
  };

  const handleImport = async () => {
    setImporting(true);
    setError(null);
    setMessage(null);
    try {
      const filePath = await open({
        multiple: false,
        filters: [BACKUP_FILTER],
      });
      if (!filePath) {
        return;
      }
      const confirmed = await ask(
        "将按 id 合并分组，再按 id + 创建时间合并便贴（同条覆盖，冲突则保留双方），并替换本机设置，是否继续？",
        {
          title: "导入数据",
          kind: "warning",
        },
      );
      if (!confirmed) {
        return;
      }
      await importData(filePath);
      await onImported();
      setMessage("导入成功");
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setImporting(false);
    }
  };

  const opacityPercent = Math.round(opacity * 100);
  const dockOpacityPercent = Math.round(dockOpacity * 100);
  const busy = saving || resetting || exporting || importing;

  return (
    <div className="settings">
      <div className="settings__body">
        <label className="settings__field">
          <span className="settings__label">
            窗口宽度
            <span className="settings__value">{Math.round(width)} px</span>
          </span>
          <input
            type="range"
            className="settings__range"
            min={WIDTH_MIN}
            max={WIDTH_MAX}
            step={10}
            value={width}
            onChange={(e) => setWidth(Number(e.target.value))}
          />
        </label>

        <label className="settings__field">
          <span className="settings__label">
            窗口高度
            <span className="settings__value">{Math.round(height)} px</span>
          </span>
          <input
            type="range"
            className="settings__range"
            min={HEIGHT_MIN}
            max={HEIGHT_MAX}
            step={10}
            value={height}
            onChange={(e) => setHeight(Number(e.target.value))}
          />
        </label>

        <label className="settings__field">
          <span className="settings__label">
            窗口透明度
            <span className="settings__value">{opacityPercent}%</span>
          </span>
          <input
            type="range"
            className="settings__range"
            min={OPACITY_MIN * 100}
            max={OPACITY_MAX * 100}
            step={1}
            value={opacityPercent}
            onChange={(e) => {
              const next = Number(e.target.value) / 100;
              setOpacity(next);
              if (!dockPreviewActive) {
                onOpacityPreview(next);
              }
            }}
          />
        </label>

        <label className="settings__field">
          <span className="settings__label">
            吸附图标透明度
            <span className="settings__value">{dockOpacityPercent}%</span>
          </span>
          <input
            type="range"
            className="settings__range"
            min={OPACITY_MIN * 100}
            max={OPACITY_MAX * 100}
            step={1}
            value={dockOpacityPercent}
            onChange={(e) => {
              const next = Number(e.target.value) / 100;
              setDockOpacity(next);
              onDockOpacityPreview(next);
            }}
          />
        </label>

        <label className="settings__field">
          <span className="settings__label">
            条目上限
            <span className="settings__value">{maxItems} 条</span>
          </span>
          <input
            type="range"
            className="settings__range"
            min={MAX_ITEMS_MIN}
            max={MAX_ITEMS_MAX}
            step={1}
            value={maxItems}
            onChange={(e) => setMaxItems(Number(e.target.value))}
          />
        </label>

        <div className="settings__section">
          <span className="settings__section-title">数据</span>
          <div className="settings__data-actions">
            <button
              type="button"
              className="settings__btn settings__btn--ghost"
              disabled={busy}
              onClick={() => void handleExport()}
            >
              {exporting ? "导出中…" : "导出数据"}
            </button>
            <button
              type="button"
              className="settings__btn settings__btn--ghost"
              disabled={busy}
              onClick={() => void handleImport()}
            >
              {importing ? "导入中…" : "导入数据"}
            </button>
          </div>
        </div>
      </div>

      {message && <div className="settings__message">{message}</div>}
      {error && <div className="panel__error settings__error">{error}</div>}

      <div className="settings__actions">
        <button
          type="button"
          className="settings__btn settings__btn--ghost"
          disabled={busy}
          onClick={() => void handleReset()}
        >
          {resetting ? "重置中…" : "重置"}
        </button>
        <button
          type="button"
          className="settings__btn settings__btn--ghost"
          disabled={busy}
          onClick={onBack}
        >
          取消
        </button>
        <button
          type="button"
          className="settings__btn settings__btn--primary"
          disabled={busy}
          onClick={() => void handleSave()}
        >
          {saving ? "保存中…" : "保存"}
        </button>
      </div>
    </div>
  );
}
