import { invoke } from "@tauri-apps/api/core";
import type {
  SessionQuery,
  SessionList,
  Session,
  Analytics,
  SearchQuery,
  SearchResults,
  IndexStatus,
} from "$lib/types/backend";

/**
 * Real Tauri API layer
 *
 * Calls Rust backend commands via Tauri's invoke()
 * This will be implemented when Phase 2 (Rust Backend) is complete
 */

export const realApi = {
  sessions: {
    getAll: async (query: SessionQuery): Promise<SessionList> => {
      return await invoke("get_sessions", { query });
    },

    getById: async (id: string): Promise<Session | null> => {
      return await invoke("get_session", { id });
    },

    getProjects: async (): Promise<string[]> => {
      return await invoke("get_projects");
    },

    getBranches: async (project?: string): Promise<string[]> => {
      return await invoke("get_branches", { project });
    },
  },

  analytics: {
    getAll: async (): Promise<Analytics> => {
      return await invoke("get_analytics");
    },

    getByDateRange: async (
      startDate: number,
      endDate: number,
    ): Promise<Analytics> => {
      return await invoke("get_analytics_by_date_range", {
        startDate,
        endDate,
      });
    },
  },

  search: {
    query: async (query: SearchQuery): Promise<SearchResults> => {
      return await invoke("search_sessions", { query });
    },
  },

  index: {
    getStatus: async (): Promise<IndexStatus> => {
      return await invoke("get_index_status");
    },

    reindexAll: async (): Promise<void> => {
      return await invoke("reindex_all");
    },
  },
};

export default realApi;
