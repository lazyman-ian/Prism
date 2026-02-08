/**
 * Tauri environment utilities
 */

/**
 * Check if running in Tauri environment
 * @returns true if running in Tauri desktop app, false if running in browser
 */
export function isTauri(): boolean {
	return typeof window !== 'undefined' && '__TAURI__' in window;
}
