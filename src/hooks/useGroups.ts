import { useCallback, useEffect, useState } from "react";
import { addGroup, deleteGroup, listGroups, renameGroup } from "../api/groups";
import type { Group } from "../types";

export function useGroups() {
  const [groups, setGroups] = useState<Group[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    try {
      setError(null);
      const data = await listGroups();
      setGroups(data);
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
    async (name: string) => {
      try {
        setError(null);
        const group = await addGroup(name);
        setGroups((prev) => [...prev, group]);
        return group;
      } catch (e) {
        const message = e instanceof Error ? e.message : String(e);
        setError(message);
        throw e;
      }
    },
    [],
  );

  const rename = useCallback(async (id: number, name: string) => {
    try {
      setError(null);
      const group = await renameGroup(id, name);
      setGroups((prev) => prev.map((g) => (g.id === id ? group : g)));
      return group;
    } catch (e) {
      const message = e instanceof Error ? e.message : String(e);
      setError(message);
      throw e;
    }
  }, []);

  const remove = useCallback(async (id: number) => {
    try {
      setError(null);
      await deleteGroup(id);
      setGroups((prev) => prev.filter((g) => g.id !== id));
    } catch (e) {
      const message = e instanceof Error ? e.message : String(e);
      setError(message);
      throw e;
    }
  }, []);

  return { groups, loading, error, refresh, create, rename, remove };
}
