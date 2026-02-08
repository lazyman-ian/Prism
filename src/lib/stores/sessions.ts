/**
 * Session store - Reactive state management
 */
import { writable, derived } from 'svelte/store';
import type { SessionSummary } from '$lib/types/backend';
import { getAllSessions } from '$lib/api/sessions';
import { mockSessionSummaries } from '$lib/mocks/sessions';
import { getUserFriendlyError } from '$lib/utils/errors';

// Check if running in Tauri environment
const isTauri = typeof window !== 'undefined' && '__TAURI__' in window;

interface SessionsState {
	sessions: SessionSummary[];
	loading: boolean;
	error: string | null;
}

const initialState: SessionsState = {
	sessions: [],
	loading: false,
	error: null
};

function createSessionsStore() {
	const { subscribe, set, update } = writable<SessionsState>(initialState);

	return {
		subscribe,

		/**
		 * Load all sessions
		 */
		async loadSessions() {
			update(state => ({ ...state, loading: true, error: null }));

			try {
				let sessions: SessionSummary[];

				if (isTauri) {
					// Production: Use Tauri API
					sessions = await getAllSessions();
				} else {
					// Development: Use mock data
					console.info('Running in dev mode, using mock data');
					// Simulate API delay
					await new Promise(resolve => setTimeout(resolve, 500));
					sessions = mockSessionSummaries;
				}

				update(state => ({ ...state, sessions, loading: false }));
			} catch (error) {
				const errorMessage = getUserFriendlyError(error);
				update(state => ({ ...state, loading: false, error: errorMessage }));
				console.error('Failed to load sessions:', error);

				// If running in dev mode and API fails, fallback to mock data
				if (!isTauri && !mockSessionSummaries) {
					console.warn('Mock data not available, showing empty state');
				}
			}
		},

		/**
		 * Retry loading sessions
		 */
		async retry() {
			await this.loadSessions();
		},

		/**
		 * Reset store to initial state
		 */
		reset() {
			set(initialState);
		}
	};
}

export const sessionsStore = createSessionsStore();

// Derived store for easy access to loading state
export const isLoading = derived(sessionsStore, $store => $store.loading);

// Derived store for error state
export const error = derived(sessionsStore, $store => $store.error);

// Derived store for sessions data
export const sessions = derived(sessionsStore, $store => $store.sessions);
