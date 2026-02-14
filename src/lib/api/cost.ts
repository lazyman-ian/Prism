/**
 * Cost Analytics API - Tauri backend integration
 */
import { invoke } from "@tauri-apps/api/core";
import type { CostAnalytics, TokenUsage } from "$lib/types/api";

const isTauri =
  typeof window !== "undefined" && "isTauri" in window && !!window.isTauri;

function createEmptyCostAnalytics(): CostAnalytics {
  return {
    total_cost_usd: 0,
    total_input_tokens: 0,
    total_output_tokens: 0,
    total_cache_creation_tokens: 0,
    total_cache_read_tokens: 0,
    cache_savings_usd: 0,
    by_model: {},
    by_project: {},
    by_date: [],
  };
}

/**
 * Get cost analytics data
 * @param dateRange Optional [start_ms, end_ms]
 * @param project Optional project name filter
 */
export async function getCostAnalytics(
  dateRange?: [number, number],
  project?: string,
): Promise<CostAnalytics> {
  if (!isTauri) return createEmptyCostAnalytics();
  try {
    return await invoke<CostAnalytics>("get_cost_analytics", {
      dateRange: dateRange ?? null,
      project: project ?? null,
    });
  } catch (error) {
    console.error("Failed to get cost analytics:", error);
    return createEmptyCostAnalytics();
  }
}

/**
 * Get token usage details for a specific session
 */
export async function getSessionCost(sessionId: string): Promise<TokenUsage[]> {
  if (!isTauri) return [];
  try {
    return await invoke<TokenUsage[]>("get_session_cost", { sessionId });
  } catch (error) {
    console.error("Failed to get session cost:", error);
    return [];
  }
}
