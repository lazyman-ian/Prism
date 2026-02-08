/**
 * File Watcher store - Manages file watching state
 */
import { writable } from "svelte/store";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

const isTauri =
  typeof window !== "undefined" && "isTauri" in window && !!window.isTauri;

interface WatcherState {
  active: boolean;
  loading: boolean;
  error: string | null;
  lastEvent: {
    sessionId: string;
    changeType: "created" | "modified" | "deleted";
    timestamp: number;
  } | null;
}

const initialState: WatcherState = {
  active: false,
  loading: false,
  error: null,
  lastEvent: null,
};

function createWatcherStore() {
  const { subscribe, update } = writable<WatcherState>(initialState);
  let unlistenFn: (() => void) | null = null;

  return {
    subscribe,

    /**
     * Start file watcher
     */
    async start() {
      if (!isTauri) {
        update((state) => ({ ...state, active: true }));
        return;
      }

      update((state) => ({ ...state, loading: true, error: null }));

      try {
        // Start watcher backend
        await invoke("start_watcher");

        // Listen for file change events
        if (!unlistenFn) {
          unlistenFn = await listen<{
            session_id: string;
            change_type: string;
            timestamp: number;
          }>("session-file-changed", (event) => {
            update((state) => ({
              ...state,
              lastEvent: {
                sessionId: event.payload.session_id,
                changeType: event.payload.change_type as
                  | "created"
                  | "modified"
                  | "deleted",
                timestamp: event.payload.timestamp,
              },
            }));
          });
        }

        update((state) => ({ ...state, active: true, loading: false }));
      } catch (error) {
        console.error("Failed to start watcher:", error);
        update((state) => ({
          ...state,
          active: false,
          loading: false,
          error: error instanceof Error ? error.message : String(error),
        }));
      }
    },

    /**
     * Stop file watcher
     */
    async stop() {
      if (!isTauri) {
        update((state) => ({ ...state, active: false }));
        return;
      }

      update((state) => ({ ...state, loading: true, error: null }));

      try {
        await invoke("stop_watcher");

        // Unlisten from events
        if (unlistenFn) {
          unlistenFn();
          unlistenFn = null;
        }

        update((state) => ({
          ...state,
          active: false,
          loading: false,
          lastEvent: null,
        }));
      } catch (error) {
        console.error("Failed to stop watcher:", error);
        update((state) => ({
          ...state,
          loading: false,
          error: error instanceof Error ? error.message : String(error),
        }));
      }
    },

    /**
     * Reset error state
     */
    clearError() {
      update((state) => ({ ...state, error: null }));
    },
  };
}

export const watcherStore = createWatcherStore();
