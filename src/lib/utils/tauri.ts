/**
 * Tauri environment utilities
 */

/**
 * Check if running in Tauri environment
 * Tauri 2.x uses window.isTauri property (added in 2.0.0-beta.9)
 * @returns true if running in Tauri desktop app, false if running in browser
 */
export function isTauri(): boolean {
  // Tauri 2.x official method
  if (typeof window !== "undefined" && "isTauri" in window) {
    return !!(window as Window & { isTauri?: boolean }).isTauri;
  }
  // Fallback to __TAURI__ for older versions
  return (
    typeof window !== "undefined" && "isTauri" in window && !!window.isTauri
  );
}
