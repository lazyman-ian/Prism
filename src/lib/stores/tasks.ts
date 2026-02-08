/**
 * Task store - Reactive state management
 */
import { writable, derived } from "svelte/store";
import type { Task } from "$lib/types/api";
import { getTasks } from "$lib/api/tasks";
import { mockTasks } from "$lib/mocks/tasks";

// Check if running in Tauri environment
const isTauri =
  typeof window !== "undefined" && "isTauri" in window && !!window.isTauri;

interface TasksState {
  tasks: Task[];
  loading: boolean;
  error: string | null;
}

const initialState: TasksState = {
  tasks: [],
  loading: false,
  error: null,
};

function createTasksStore() {
  const { subscribe, set, update } = writable<TasksState>(initialState);

  return {
    subscribe,

    /**
     * Load all tasks
     */
    async loadTasks() {
      update((state) => ({ ...state, loading: true, error: null }));

      try {
        let tasks: Task[];

        if (isTauri) {
          // Production: Use Tauri API
          tasks = await getTasks();
        } else {
          // Development: Use mock data
          await new Promise((resolve) => setTimeout(resolve, 300));
          tasks = mockTasks;
        }

        update((state) => ({ ...state, tasks, loading: false }));
      } catch (error) {
        const errorMessage =
          error instanceof Error ? error.message : "Failed to load tasks";
        update((state) => ({ ...state, loading: false, error: errorMessage }));
        console.error("Failed to load tasks:", error);
      }
    },

    /**
     * Update task status
     */
    async updateTaskStatus(taskId: string, status: Task["status"]) {
      // Optimistically update UI
      update((state) => ({
        ...state,
        tasks: state.tasks.map((task) =>
          task.id === taskId
            ? { ...task, status, updated_at: Date.now() }
            : task,
        ),
      }));

      // Call backend API if in Tauri
      if (isTauri) {
        try {
          const { invoke } = await import("@tauri-apps/api/core");
          await invoke("update_task_status", {
            taskId,
            status,
            teamName: null,
          });
        } catch (error) {
          console.error("Failed to update task status:", error);
          // Reload tasks to revert optimistic update
          await this.loadTasks();
          throw error;
        }
      }
    },

    /**
     * Retry loading tasks
     */
    async retry() {
      await this.loadTasks();
    },

    /**
     * Reset store to initial state
     */
    reset() {
      set(initialState);
    },
  };
}

export const tasksStore = createTasksStore();

// Derived stores for easy access
export const isLoading = derived(tasksStore, ($store) => $store.loading);
export const error = derived(tasksStore, ($store) => $store.error);
export const tasks = derived(tasksStore, ($store) => $store.tasks);

// Derived stores for task groups
export const pendingTasks = derived(tasks, ($tasks) =>
  $tasks.filter((t) => t.status === "pending"),
);

export const inProgressTasks = derived(tasks, ($tasks) =>
  $tasks.filter((t) => t.status === "in_progress"),
);

export const completedTasks = derived(tasks, ($tasks) =>
  $tasks.filter((t) => t.status === "completed"),
);
