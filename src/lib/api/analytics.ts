/**
 * Analytics API - Tauri backend integration
 */
import { invoke } from "@tauri-apps/api/core";
import type { Analytics } from "$lib/types/api";

/**
 * Get analytics data
 * @param dateRange Optional date range [start_timestamp, end_timestamp] in milliseconds
 */
export async function getAnalytics(
  dateRange?: [number, number],
): Promise<Analytics> {
  try {
    return await invoke<Analytics>("get_analytics", {
      dateRange: dateRange ?? null,
    });
  } catch (error) {
    console.error("Failed to get analytics:", error);
    throw new Error(`Failed to get analytics: ${error}`);
  }
}
