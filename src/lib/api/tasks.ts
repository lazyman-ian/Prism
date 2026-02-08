/**
 * Task API - Tauri backend integration
 */
import { invoke } from "@tauri-apps/api/core";
import type { Task } from "$lib/types/backend";

/**
 * Fetch all tasks from team task management
 * @param teamName Optional team name (defaults to first found team)
 */
export async function getTasks(teamName?: string): Promise<Task[]> {
  try {
    return await invoke<Task[]>("get_tasks", { teamName });
  } catch (error) {
    console.error("Failed to fetch tasks:", error);
    throw new Error(`Failed to fetch tasks: ${error}`);
  }
}
