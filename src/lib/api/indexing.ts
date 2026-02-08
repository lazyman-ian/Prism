/**
 * Indexing API - Tauri backend integration
 */
import { invoke } from "@tauri-apps/api/core";
import type { IndexStatus } from "$lib/types/api";

/**
 * Get current index status
 */
export async function getIndexStatus(): Promise<IndexStatus> {
  try {
    return await invoke<IndexStatus>("get_index_status");
  } catch (error) {
    console.error("Failed to get index status:", error);
    throw new Error(`Failed to get index status: ${error}`);
  }
}
