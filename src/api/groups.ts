import { invoke } from "@tauri-apps/api/core";
import type { Group } from "../types";

export async function listGroups(): Promise<Group[]> {
  return invoke<Group[]>("list_groups");
}

export async function addGroup(name: string): Promise<Group> {
  return invoke<Group>("add_group", { name });
}

export async function renameGroup(id: number, name: string): Promise<Group> {
  return invoke<Group>("rename_group", { id, name });
}

export async function deleteGroup(id: number): Promise<void> {
  return invoke("delete_group", { id });
}
