/**
 * Command Palette store - Global search across sessions, tasks, and plans
 */
import { writable, derived } from "svelte/store";
import { goto } from "$app/navigation";
import { getAllSessions } from "$lib/api/sessions";
import { getTasks } from "$lib/api/tasks";
import { getPlans } from "$lib/api/plans";
import type { SessionSummary, Task, Plan } from "$lib/types/api";

// Check if running in Tauri environment
const isTauri =
  typeof window !== "undefined" && "isTauri" in window && !!window.isTauri;

export interface CommandItem {
  id: string;
  type: "session" | "task" | "plan" | "action";
  title: string;
  subtitle?: string;
  icon?: string;
  timestamp?: number;
  action: () => void;
}

interface CommandPaletteState {
  open: boolean;
  query: string;
  results: CommandItem[];
  loading: boolean;
  selectedIndex: number;
}

const initialState: CommandPaletteState = {
  open: false,
  query: "",
  results: [],
  loading: false,
  selectedIndex: 0,
};

let searchTimer: ReturnType<typeof setTimeout> | null = null;
const DEBOUNCE_MS = 150;

function createCommandPaletteStore() {
  const { subscribe, update } = writable<CommandPaletteState>(initialState);

  // Static navigation actions
  const navigationActions: CommandItem[] = [
    {
      id: "nav-dashboard",
      type: "action",
      title: "Dashboard",
      subtitle: "Go to dashboard",
      icon: "home",
      action: () => goto("/"),
    },
    {
      id: "nav-sessions",
      type: "action",
      title: "Sessions",
      subtitle: "View all sessions",
      icon: "sessions",
      action: () => goto("/sessions"),
    },
    {
      id: "nav-tasks",
      type: "action",
      title: "Tasks",
      subtitle: "View all tasks",
      icon: "tasks",
      action: () => goto("/tasks"),
    },
    {
      id: "nav-plans",
      type: "action",
      title: "Plans",
      subtitle: "View all plans",
      icon: "plans",
      action: () => goto("/plans"),
    },
    {
      id: "nav-analytics",
      type: "action",
      title: "Analytics",
      subtitle: "View analytics",
      icon: "analytics",
      action: () => goto("/analytics"),
    },
    {
      id: "nav-monitor",
      type: "action",
      title: "Monitor",
      subtitle: "Real-time monitoring",
      icon: "monitor",
      action: () => goto("/monitor"),
    },
    {
      id: "nav-insights",
      type: "action",
      title: "Insights",
      subtitle: "View insights",
      icon: "insights",
      action: () => goto("/insights"),
    },
    {
      id: "nav-settings",
      type: "action",
      title: "Settings",
      subtitle: "App settings",
      icon: "settings",
      action: () => goto("/settings"),
    },
  ];

  async function search(query: string) {
    if (!query.trim()) {
      // Show navigation actions when query is empty
      update((state) => ({
        ...state,
        results: navigationActions,
        loading: false,
      }));
      return;
    }

    update((state) => ({ ...state, loading: true }));

    // Clear previous timer
    if (searchTimer) {
      clearTimeout(searchTimer);
    }

    // Debounce search
    searchTimer = setTimeout(async () => {
      try {
        const lowerQuery = query.toLowerCase();

        // Search navigation actions
        const matchedActions = navigationActions.filter(
          (action) =>
            action.title.toLowerCase().includes(lowerQuery) ||
            action.subtitle?.toLowerCase().includes(lowerQuery),
        );

        // In development mode without Tauri, only show actions
        if (!isTauri) {
          update((state) => ({
            ...state,
            results: matchedActions,
            loading: false,
          }));
          return;
        }

        // Search sessions, tasks, and plans in parallel
        const [sessions, tasks, plans] = await Promise.all([
          getAllSessions().catch(() => [] as SessionSummary[]),
          getTasks().catch(() => [] as Task[]),
          getPlans().catch(() => [] as Plan[]),
        ]);

        // Convert to CommandItems
        const sessionItems: CommandItem[] = sessions
          .filter((s) => s.project_name?.toLowerCase().includes(lowerQuery))
          .slice(0, 20)
          .map((s) => ({
            id: `session-${s.id}`,
            type: "session" as const,
            title: s.project_name || "Unnamed Project",
            subtitle: `${s.message_count} messages • ${s.git_branch || "no branch"}`,
            timestamp: s.started_at,
            action: () => goto(`/sessions/${s.id}`),
          }));

        const taskItems: CommandItem[] = tasks
          .filter(
            (t) =>
              t.subject.toLowerCase().includes(lowerQuery) ||
              t.description?.toLowerCase().includes(lowerQuery),
          )
          .slice(0, 15)
          .map((t) => ({
            id: `task-${t.id}`,
            type: "task" as const,
            title: t.subject,
            subtitle: t.description?.substring(0, 80),
            timestamp: t.created_at,
            action: () => goto(`/tasks?id=${t.id}`),
          }));

        const planItems: CommandItem[] = plans
          .filter(
            (p) =>
              p.title.toLowerCase().includes(lowerQuery) ||
              p.content?.toLowerCase().includes(lowerQuery),
          )
          .slice(0, 15)
          .map((p) => ({
            id: `plan-${p.id}`,
            type: "plan" as const,
            title: p.title,
            subtitle: `${p.status} • ${p.file_path.split("/").pop()}`,
            timestamp: p.created_at,
            action: () => goto(`/plans?id=${p.id}`),
          }));

        // Combine and limit to 50 results
        const allResults = [
          ...matchedActions,
          ...sessionItems,
          ...taskItems,
          ...planItems,
        ].slice(0, 50);

        update((state) => ({
          ...state,
          results: allResults,
          loading: false,
          selectedIndex: 0,
        }));
      } catch (error) {
        console.error("Search failed:", error);
        update((state) => ({ ...state, loading: false, results: [] }));
      }
    }, DEBOUNCE_MS);
  }

  return {
    subscribe,

    /**
     * Open command palette
     */
    open() {
      update((state) => ({ ...state, open: true, results: navigationActions }));
    },

    /**
     * Close command palette
     */
    close() {
      update((state) => ({
        ...state,
        open: false,
        query: "",
        results: [],
        selectedIndex: 0,
      }));
      if (searchTimer) {
        clearTimeout(searchTimer);
      }
    },

    /**
     * Set search query
     */
    setQuery(query: string) {
      update((state) => ({ ...state, query }));
      search(query);
    },

    /**
     * Move selection up
     */
    selectPrevious() {
      update((state) => ({
        ...state,
        selectedIndex:
          state.selectedIndex > 0
            ? state.selectedIndex - 1
            : state.results.length - 1,
      }));
    },

    /**
     * Move selection down
     */
    selectNext() {
      update((state) => ({
        ...state,
        selectedIndex:
          state.selectedIndex < state.results.length - 1
            ? state.selectedIndex + 1
            : 0,
      }));
    },

    /**
     * Execute selected command
     */
    executeSelected() {
      // Get current state snapshot
      let currentState: CommandPaletteState = initialState;
      const unsubscribe = subscribe((state) => {
        currentState = state;
      });
      unsubscribe();

      const result = currentState.results[currentState.selectedIndex];
      if (result) {
        result.action();
        this.close();
      }
    },

    /**
     * Execute command by ID
     */
    execute(id: string) {
      // Get current state snapshot
      let currentState: CommandPaletteState = initialState;
      const unsubscribe = subscribe((state) => {
        currentState = state;
      });
      unsubscribe();

      const result = currentState.results.find((r) => r.id === id);
      if (result) {
        result.action();
        this.close();
      }
    },
  };
}

export const commandPaletteStore = createCommandPaletteStore();

// Derived stores
export const isOpen = derived(commandPaletteStore, ($store) => $store.open);
export const query = derived(commandPaletteStore, ($store) => $store.query);
export const results = derived(commandPaletteStore, ($store) => $store.results);
export const isLoading = derived(
  commandPaletteStore,
  ($store) => $store.loading,
);
export const selectedIndex = derived(
  commandPaletteStore,
  ($store) => $store.selectedIndex,
);
