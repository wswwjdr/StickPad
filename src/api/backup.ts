import { invoke } from "@tauri-apps/api/core";

export async function exportData(filePath: string): Promise<void> {
  await invoke("export_to_path", { path: filePath });
}

export async function importData(filePath: string): Promise<void> {
  await invoke("import_from_path", { path: filePath });
}
