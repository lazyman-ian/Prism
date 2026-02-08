import type { Analytics, DailyStats } from "$lib/types/backend";

/**
 * Mock analytics data for dashboard and analytics pages
 */

const now = Date.now();
const DAY_MS = 24 * 60 * 60 * 1000;

// Generate daily stats for last 30 days
const generateDailyStats = (): DailyStats[] => {
  const stats: DailyStats[] = [];
  for (let i = 29; i >= 0; i--) {
    const date = new Date(now - i * DAY_MS);
    const dateStr = date.toISOString().split("T")[0] ?? "";
    stats.push({
      date: dateStr,
      session_count: Math.floor(Math.random() * 8) + 2, // 2-10 sessions/day
      total_duration_ms: Math.floor(Math.random() * 10 * 60 * 60 * 1000), // 0-10 hours
      message_count: Math.floor(Math.random() * 400) + 100, // 100-500 messages/day
    });
  }
  return stats;
};

export const mockAnalytics: Analytics = {
  total_sessions: 234,
  total_duration_ms: 187 * 60 * 60 * 1000, // 187 hours total
  total_messages: 12456,
  total_tool_uses: 9823,
  avg_session_duration_ms: 48 * 60 * 1000, // 48 minutes average

  by_project: {
    "housesigma-ios-native": {
      project_name: "housesigma-ios-native",
      session_count: 89,
      total_duration_ms: 72 * 60 * 60 * 1000,
      last_activity: now - 2 * 60 * 60 * 1000, // 2 hours ago
    },
    "housesigma-android-native": {
      project_name: "housesigma-android-native",
      session_count: 67,
      total_duration_ms: 54 * 60 * 60 * 1000,
      last_activity: now - DAY_MS - 2 * 60 * 60 * 1000,
    },
    "housesigma-web": {
      project_name: "housesigma-web",
      session_count: 45,
      total_duration_ms: 38 * 60 * 60 * 1000,
      last_activity: now - 7 * DAY_MS,
    },
    "claude-session-manage": {
      project_name: "claude-session-manage",
      session_count: 12,
      total_duration_ms: 8 * 60 * 60 * 1000,
      last_activity: now - 30 * 60 * 1000, // 30 min ago
    },
    "api-service": {
      project_name: "api-service",
      session_count: 21,
      total_duration_ms: 15 * 60 * 60 * 1000,
      last_activity: now - 5 * DAY_MS,
    },
  },

  by_tool: {
    Read: {
      tool_name: "Read",
      use_count: 2845,
      avg_duration_ms: 234,
      success_rate: 0.98,
    },
    Write: {
      tool_name: "Write",
      use_count: 1678,
      avg_duration_ms: 456,
      success_rate: 0.95,
    },
    Edit: {
      tool_name: "Edit",
      use_count: 2123,
      avg_duration_ms: 378,
      success_rate: 0.96,
    },
    Bash: {
      tool_name: "Bash",
      use_count: 1456,
      avg_duration_ms: 1234,
      success_rate: 0.89,
    },
    Glob: {
      tool_name: "Glob",
      use_count: 789,
      avg_duration_ms: 156,
      success_rate: 0.99,
    },
    Grep: {
      tool_name: "Grep",
      use_count: 456,
      avg_duration_ms: 189,
      success_rate: 0.97,
    },
    Task: {
      tool_name: "Task",
      use_count: 234,
      avg_duration_ms: 2345,
      success_rate: 0.92,
    },
    WebSearch: {
      tool_name: "WebSearch",
      use_count: 123,
      avg_duration_ms: 1567,
      success_rate: 0.94,
    },
    WebFetch: {
      tool_name: "WebFetch",
      use_count: 89,
      avg_duration_ms: 1876,
      success_rate: 0.91,
    },
    AskUserQuestion: {
      tool_name: "AskUserQuestion",
      use_count: 30,
      avg_duration_ms: 45678,
      success_rate: 1.0,
    },
  },

  by_date: generateDailyStats(),
};

export default mockAnalytics;
