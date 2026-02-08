/**
 * History API - Tauri backend integration
 */
import { invoke } from "@tauri-apps/api/core";
import type { HistoryEntry } from "$lib/types/backend";

/**
 * Get command history
 */
export async function getHistory(limit?: number): Promise<HistoryEntry[]> {
  try {
    return await invoke<HistoryEntry[]>("get_history", { limit: limit ?? 100 });
  } catch (error) {
    console.error("Failed to get history:", error);
    throw new Error(`Failed to get history: ${error}`);
  }
}
