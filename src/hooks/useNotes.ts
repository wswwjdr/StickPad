import { useCallback, useEffect, useState } from "react";
import {
  addNote,
  deleteNote,
  listNotes,
  moveNoteDown,
  moveNoteToPosition,
  moveNoteUp,
  setNotesGroup,
  updateNote,
} from "../api/notes";
import type { MoveGroupFilter, Note } from "../types";

export function useNotes() {
  const [notes, setNotes] = useState<Note[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    try {
      setError(null);
      const data = await listNotes();
      setNotes(data);
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  const create = useCallback(
    async (content: string, remark: string, groupId: number | null) => {
      await addNote(content, remark, groupId);
      await refresh();
    },
    [refresh],
  );

  const update = useCallback(
    async (
      id: number,
      content: string,
      remark: string,
      isSensitive: boolean,
      groupId: number | null,
    ) => {
      try {
        setError(null);
        const note = await updateNote(id, content, remark, isSensitive, groupId);
        setNotes((prev) => prev.map((n) => (n.id === id ? note : n)));
      } catch (e) {
        const message = e instanceof Error ? e.message : String(e);
        setError(message);
        throw e;
      }
    },
    [],
  );

  /**
   * 将选中的便贴原子地设置至同一分组；`null` 代表未分组。
   */
  const setGroup = useCallback(async (ids: number[], groupId: number | null) => {
    try {
      setError(null);
      const data = await setNotesGroup(ids, groupId);
      setNotes(data);
    } catch (e) {
      const message = e instanceof Error ? e.message : String(e);
      setError(message);
      throw e;
    }
  }, []);

  const remove = useCallback(async (id: number) => {
    await deleteNote(id);
    setNotes((prev) => prev.filter((n) => n.id !== id));
  }, []);

  const moveUp = useCallback(async (id: number, groupFilter: MoveGroupFilter) => {
    const data = await moveNoteUp(id, groupFilter);
    setNotes(data);
  }, []);

  const moveDown = useCallback(async (id: number, groupFilter: MoveGroupFilter) => {
    const data = await moveNoteDown(id, groupFilter);
    setNotes(data);
  }, []);

  const moveTo = useCallback(
    async (id: number, position: number, groupFilter: MoveGroupFilter) => {
      const data = await moveNoteToPosition(id, position, groupFilter);
      setNotes(data);
    },
    [],
  );

  return { notes, loading, error, refresh, create, update, setGroup, remove, moveUp, moveDown, moveTo };
}
