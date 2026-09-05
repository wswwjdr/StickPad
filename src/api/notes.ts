import { invoke } from "@tauri-apps/api/core";
import type { MoveGroupFilter, Note } from "../types";

export async function listNotes(): Promise<Note[]> {
  return invoke<Note[]>("list_notes");
}

export async function addNote(
  content: string,
  remark: string,
  groupId: number | null,
): Promise<Note> {
  return invoke<Note>("add_note", { content, remark, groupId });
}

export async function updateNote(
  id: number,
  content: string,
  remark: string,
  isSensitive: boolean,
  groupId: number | null,
): Promise<Note> {
  return invoke<Note>("update_note", {
    id,
    content,
    remark,
    isSensitive,
    groupId,
  });
}

/**
 * 原子地将多个便贴设置为同一分组；`null` 表示移至未分组。
 */
export async function setNotesGroup(ids: number[], groupId: number | null): Promise<Note[]> {
  return invoke<Note[]>("set_notes_group", { ids, groupId });
}

export async function deleteNote(id: number): Promise<void> {
  return invoke("delete_note", { id });
}

export async function copyNote(content: string): Promise<void> {
  return invoke("copy_note", { content });
}

export async function moveNoteUp(
  id: number,
  groupFilter: MoveGroupFilter,
): Promise<Note[]> {
  return invoke<Note[]>("move_note_up", { id, groupFilter });
}

export async function moveNoteDown(
  id: number,
  groupFilter: MoveGroupFilter,
): Promise<Note[]> {
  return invoke<Note[]>("move_note_down", { id, groupFilter });
}

export async function moveNoteToPosition(
  id: number,
  position: number,
  groupFilter: MoveGroupFilter,
): Promise<Note[]> {
  return invoke<Note[]>("move_note_to_position", { id, position, groupFilter });
}
