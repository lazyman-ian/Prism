/**
 * Plan store - Reactive state management
 */
import { writable, derived } from "svelte/store";
import type { Plan } from "$lib/types/api";
import { getPlans } from "$lib/api/plans";
import { mockPlans } from "$lib/mocks/plans";

// Check if running in Tauri environment
const isTauri =
  typeof window !== "undefined" && "isTauri" in window && !!window.isTauri;

interface PlansState {
  plans: Plan[];
  loading: boolean;
  error: string | null;
}

const initialState: PlansState = {
  plans: [],
  loading: false,
  error: null,
};

function createPlansStore() {
  const { subscribe, set, update } = writable<PlansState>(initialState);

  return {
    subscribe,

    /**
     * Load all plans
     */
    async loadPlans() {
      update((state) => ({ ...state, loading: true, error: null }));

      try {
        let plans: Plan[];

        if (isTauri) {
          // Production: Use Tauri API
          plans = await getPlans();
        } else {
          // Development: Use mock data
          await new Promise((resolve) => setTimeout(resolve, 300));
          plans = mockPlans;
        }

        update((state) => ({ ...state, plans, loading: false }));
      } catch (error) {
        const errorMessage =
          error instanceof Error ? error.message : "Failed to load plans";
        update((state) => ({ ...state, loading: false, error: errorMessage }));
        console.error("Failed to load plans:", error);
      }
    },

    /**
     * Retry loading plans
     */
    async retry() {
      await this.loadPlans();
    },

    /**
     * Reset store to initial state
     */
    reset() {
      set(initialState);
    },
  };
}

export const plansStore = createPlansStore();

// Derived stores for easy access
export const isLoading = derived(plansStore, ($store) => $store.loading);
export const error = derived(plansStore, ($store) => $store.error);
export const plans = derived(plansStore, ($store) => $store.plans);
