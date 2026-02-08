/**
 * Session API - Tauri backend integration
 */
import { invoke } from "@tauri-apps/api/core";
import type {
  SessionSummary,
  SessionQuery,
  SessionList,
  Session,
} from "$lib/types/backend";

/**
 * Fetch sessions with pagination and filters
 */
export async function getSessions(query: SessionQuery): Promise<SessionList> {
  try {
    return await invoke<SessionList>("get_sessions", { query });
  } catch (error) {
    console.error("Failed to fetch sessions:", error);
    throw new Error(`Failed to fetch sessions: ${error}`);
  }
}

/**
 * Fetch single session details
 */
export async function getSession(sessionId: string): Promise<Session> {
  try {
    return await invoke<Session>("get_session", { id: sessionId });
  } catch (error) {
    console.error("Failed to fetch session:", error);
    throw new Error(`Failed to fetch session: ${error}`);
  }
}

/**
 * Get all sessions (unpaginated, for filters)
 * Uses a large limit to get all sessions at once
 */
export async function getAllSessions(): Promise<SessionSummary[]> {
  try {
    const result = await invoke<SessionList>("get_sessions", {
      query: {
        limit: 1000, // Large limit to get all sessions
        sort_by: "date",
        sort_order: "desc",
      },
    });
    return result.sessions;
  } catch (error) {
    console.error("Failed to fetch all sessions:", error);
    throw new Error(`Failed to fetch all sessions: ${error}`);
  }
}
