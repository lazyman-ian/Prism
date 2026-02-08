/**
 * API Layer - Environment Switching
 * 
 * Automatically switches between mock and real API based on environment:
 * - Development + no VITE_USE_REAL_API flag → Use mock
 * - Development + VITE_USE_REAL_API=true → Use real API
 * - Production → Use real API
 * 
 * Usage in components:
 * ```typescript
 * import { api } from '$lib/api';
 * 
 * const sessions = await api.sessions.getAll({ limit: 20 });
 * ```
 */

import mockApi from './mock';
import realApi from './tauri';

// Environment detection
const isDev = import.meta.env.DEV;
const useRealApi = import.meta.env.VITE_USE_REAL_API === 'true';

// Switch between mock and real API
const useMock = isDev && !useRealApi;

export const api = useMock ? mockApi : realApi;

// Export flag for debugging
export const API_MODE = useMock ? 'mock' : 'real';

// Log API mode in development
if (isDev) {
	console.log(`[API] Using ${API_MODE} API`);
}

// Re-export types for convenience
export type * from '$lib/types/backend';
