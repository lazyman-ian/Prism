import type {
  SessionQuery,
  SessionList,
  Session,
  SessionSummary,
  Analytics,
  SearchQuery,
  SearchResults,
  IndexStatus,
} from "$lib/types/backend";
import { mockSessionSummaries, mockSessions } from "$lib/mocks/sessions";
import { mockAnalytics } from "$lib/mocks/analytics";

/**
 * Mock API layer for development
 *
 * Simulates backend Tauri commands with realistic delays and filtering
 */

// Simulate network delay (50-200ms)
const delay = (ms: number = 100) =>
  new Promise((resolve) => setTimeout(resolve, ms));

/**
 * Map API sort field names to internal SessionSummary field names
 *
 * @remarks
 * API Contract uses abstract names ('date', 'duration', 'message_count'),
 * while SessionSummary uses concrete field names ('started_at', 'duration_ms', 'message_count').
 * Backend does this mapping internally; Mock must replicate the behavior.
 */
function mapSortField(sortBy: string | null | undefined): keyof SessionSummary {
  switch (sortBy) {
    case "date":
      return "started_at";
    case "duration":
      return "duration_ms";
    case "message_count":
      return "message_count";
    default:
      return "started_at"; // Default: sort by date
  }
}

export const mockApi = {
  // ============================================================================
  // Sessions API
  // ============================================================================

  sessions: {
    /**
     * Get paginated list of sessions
     */
    getAll: async (query: SessionQuery): Promise<SessionList> => {
      await delay(80);

      let filtered = [...mockSessionSummaries];

      // Apply filters
      if (query.project) {
        filtered = filtered.filter((s) => s.project_name === query.project);
      }

      if (query.branch) {
        filtered = filtered.filter((s) => s.git_branch === query.branch);
      }

      if (query.date_range) {
        const [start, end] = query.date_range;
        filtered = filtered.filter(
          (s) => s.started_at >= start && s.started_at <= end,
        );
      }

      // Apply sorting
      const sortField = mapSortField(query.sort_by);
      const sortOrder = query.sort_order || "desc";
      filtered.sort((a, b) => {
        const aVal = (a as any)[sortField] || 0;
        const bVal = (b as any)[sortField] || 0;
        return sortOrder === "asc" ? aVal - bVal : bVal - aVal;
      });

      // Apply pagination
      const start = query.cursor ? parseInt(query.cursor) : 0;
      const limit = query.limit;
      const page = filtered.slice(start, start + limit);
      const hasMore = start + limit < filtered.length;

      return {
        sessions: page,
        next_cursor: hasMore ? String(start + limit) : null,
        total_count: filtered.length,
        has_more: hasMore,
      };
    },

    /**
     * Get single session detail
     */
    getById: async (id: string): Promise<Session | null> => {
      await delay(120);
      return mockSessions.find((s) => s.id === id) || null;
    },

    /**
     * Get unique project names
     */
    getProjects: async (): Promise<string[]> => {
      await delay(50);
      const projects = new Set(mockSessionSummaries.map((s) => s.project_name));
      return Array.from(projects).sort();
    },

    /**
     * Get unique branch names for a project
     */
    getBranches: async (project?: string): Promise<string[]> => {
      await delay(50);
      let sessions = mockSessionSummaries;
      if (project) {
        sessions = sessions.filter((s) => s.project_name === project);
      }
      const branches = new Set(
        sessions
          .map((s) => s.git_branch)
          .filter((b): b is string => b !== null),
      );
      return Array.from(branches).sort();
    },
  },

  // ============================================================================
  // Analytics API
  // ============================================================================

  analytics: {
    /**
     * Get overall analytics
     */
    getAll: async (): Promise<Analytics> => {
      await delay(150);
      return mockAnalytics;
    },

    /**
     * Get analytics for specific date range
     */
    getByDateRange: async (
      startDate: number,
      endDate: number,
    ): Promise<Analytics> => {
      await delay(150);

      // Filter daily stats by date range
      const filtered = {
        ...mockAnalytics,
        by_date: mockAnalytics.by_date.filter((stat) => {
          const statDate = new Date(stat.date).getTime();
          return statDate >= startDate && statDate <= endDate;
        }),
      };

      return filtered;
    },
  },

  // ============================================================================
  // Search API
  // ============================================================================

  search: {
    /**
     * Search sessions by query
     *
     * Edge cases covered:
     * - Empty results for queries like "nonexistent-query-xyz"
     * - Network error simulation (set VITE_MOCK_NETWORK_ERROR=true in .env)
     */
    query: async (query: SearchQuery): Promise<SearchResults> => {
      await delay(180);

      // Optional: Simulate network error
      if (import.meta.env.VITE_MOCK_NETWORK_ERROR === "true") {
        throw new Error("Network error: Failed to connect to search service");
      }

      const results = mockSessionSummaries
        .filter((session) => {
          // Simple text matching (in real app, uses Tantivy)
          const searchText =
            `${session.project_name} ${session.git_branch}`.toLowerCase();
          return searchText.includes(query.query.toLowerCase());
        })
        .slice(0, query.limit || 20)
        .map((session, index) => ({
          session_id: session.id,
          title: `${session.project_name} - ${session.git_branch || "main"}`,
          snippet: `Session on ${new Date(session.started_at).toLocaleString()}`,
          match_positions: [[0, query.query.length]] as [number, number][],
          score: 1.0 - index * 0.05,
          project_name: session.project_name,
          timestamp: session.started_at,
        }));

      // Returns empty array if no matches (handles no-results case)
      return {
        results,
        total_hits: results.length,
        search_time_ms: 12,
      };
    },
  },

  // ============================================================================
  // Index API
  // ============================================================================

  index: {
    /**
     * Get index status
     */
    getStatus: async (): Promise<IndexStatus> => {
      await delay(50);

      return {
        is_indexing: false,
        last_indexed_at: Date.now() - 5 * 60 * 1000, // 5 min ago
        total_sessions: mockSessionSummaries.length,
        index_size_bytes: 1024 * 1024 * 15, // 15 MB
      };
    },

    /**
     * Trigger full re-index
     */
    reindexAll: async (): Promise<void> => {
      await delay(2000); // Simulate longer operation
    },
  },
};

export default mockApi;
