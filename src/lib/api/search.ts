/**
 * Search API - Tauri backend integration
 */
import { invoke } from "@tauri-apps/api/core";
import type { SearchQuery, SearchResults } from "$lib/types/api";

/**
 * Search sessions by query
 */
export async function searchSessions(
  query: SearchQuery,
): Promise<SearchResults> {
  try {
    return await invoke<SearchResults>("search_sessions", { query });
  } catch (error) {
    console.error("Failed to search sessions:", error);
    throw new Error(`Failed to search sessions: ${error}`);
  }
}
