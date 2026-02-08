/**
 * Plan API - Tauri backend integration
 */
import { invoke } from "@tauri-apps/api/core";
import type { Plan } from "$lib/types/backend";

/**
 * Fetch all plans from plans directory
 */
export async function getPlans(): Promise<Plan[]> {
  try {
    return await invoke<Plan[]>("get_plans");
  } catch (error) {
    console.error("Failed to fetch plans:", error);
    throw new Error(`Failed to fetch plans: ${error}`);
  }
}
