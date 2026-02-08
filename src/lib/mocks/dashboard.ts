import { mockAnalytics } from "./analytics";

/**
 * Mock data specifically for Dashboard view
 *
 * Provides quick stats and recent activity for the dashboard
 */

const now = Date.now();
const DAY_MS = 24 * 60 * 60 * 1000;
const HOUR_MS = 60 * 60 * 1000;

/**
 * Dashboard-specific stats derived from analytics
 */
export interface DashboardStats {
  // KPI Cards
  totalSessions: number;
  activeProjects: number;
  todaySessionTime: number; // ms
  totalToolUses: number;
  avgSessionDuration: number; // ms
  topTools: Array<{ name: string; count: number }>;

  // Trends (compared to previous period)
  sessionsTrend: number; // % change
  durationTrend: number; // % change
  messagesTrend: number; // % change

  // Recent activity
  recentSessions: Array<{
    id: string;
    project: string;
    duration: number;
    timestamp: number;
    status: "completed" | "active";
  }>;

  // Activity heatmap (last 90 days)
  activityHeatmap: Array<{
    date: string; // YYYY-MM-DD
    count: number;
    level: 0 | 1 | 2 | 3 | 4; // Activity intensity
  }>;
}

// Generate activity heatmap for last 90 days
const generateActivityHeatmap = () => {
  const heatmap = [];
  for (let i = 89; i >= 0; i--) {
    const date = new Date(now - i * DAY_MS);
    const dateStr = date.toISOString().split("T")[0] ?? "";
    const count = Math.floor(Math.random() * 12); // 0-12 sessions per day
    const level =
      count === 0 ? 0 : count < 3 ? 1 : count < 6 ? 2 : count < 9 ? 3 : 4;

    heatmap.push({
      date: dateStr,
      count,
      level: level as 0 | 1 | 2 | 3 | 4,
    });
  }
  return heatmap;
};

export const mockDashboardStats: DashboardStats = {
  // KPI Cards
  totalSessions: mockAnalytics.total_sessions,
  activeProjects: Object.keys(mockAnalytics.by_project).length,
  todaySessionTime: 4 * HOUR_MS + 23 * 60 * 1000, // 4h 23m today
  totalToolUses: mockAnalytics.total_tool_uses,
  avgSessionDuration: mockAnalytics.avg_session_duration_ms,
  topTools: [
    { name: "Read", count: 2845 },
    { name: "Edit", count: 2123 },
    { name: "Write", count: 1678 },
  ],

  // Trends (vs last period)
  sessionsTrend: 12.5, // +12.5% from last month
  durationTrend: -3.2, // -3.2% (shorter sessions)
  messagesTrend: 8.7, // +8.7%

  // Recent activity (last 10 sessions)
  recentSessions: [
    {
      id: "session-003",
      project: "claude-session-manage",
      duration: 30 * 60 * 1000, // 30 min
      timestamp: now - 30 * 60 * 1000,
      status: "active",
    },
    {
      id: "session-001",
      project: "housesigma-ios-native",
      duration: 1 * HOUR_MS,
      timestamp: now - 2 * HOUR_MS,
      status: "completed",
    },
    {
      id: "session-002",
      project: "housesigma-android-native",
      duration: 1 * HOUR_MS,
      timestamp: now - DAY_MS - 3 * HOUR_MS,
      status: "completed",
    },
    {
      id: "session-004",
      project: "housesigma-web",
      duration: 45 * 60 * 1000,
      timestamp: now - 2 * DAY_MS,
      status: "completed",
    },
    {
      id: "session-005",
      project: "housesigma-ios-native",
      duration: 2 * HOUR_MS,
      timestamp: now - 3 * DAY_MS,
      status: "completed",
    },
    {
      id: "session-006",
      project: "housesigma-android-native",
      duration: 90 * 60 * 1000,
      timestamp: now - 4 * DAY_MS,
      status: "completed",
    },
    {
      id: "session-007",
      project: "api-service",
      duration: 3 * HOUR_MS,
      timestamp: now - 5 * DAY_MS,
      status: "completed",
    },
    {
      id: "session-008",
      project: "housesigma-web",
      duration: 1 * HOUR_MS,
      timestamp: now - 7 * DAY_MS,
      status: "completed",
    },
    {
      id: "session-009",
      project: "data-pipeline",
      duration: 4 * HOUR_MS,
      timestamp: now - 10 * DAY_MS,
      status: "completed",
    },
    {
      id: "session-010",
      project: "housesigma-ios-native",
      duration: 30 * 60 * 1000,
      timestamp: now - 14 * DAY_MS,
      status: "completed",
    },
  ],

  // Activity heatmap (GitHub contribution style)
  activityHeatmap: generateActivityHeatmap(),
};

/**
 * Empty state mock for testing new user experience
 *
 * Use this to test Dashboard UI when user has no sessions yet.
 * Perfect for testing "Start your first session" CTA and empty state design.
 */
export const mockEmptyDashboardStats: DashboardStats = {
  // All KPIs are zero
  totalSessions: 0,
  activeProjects: 0,
  todaySessionTime: 0,
  totalToolUses: 0,
  avgSessionDuration: 0,
  topTools: [],

  // No trends (or show as 0%)
  sessionsTrend: 0,
  durationTrend: 0,
  messagesTrend: 0,

  // No recent sessions
  recentSessions: [],

  // Empty heatmap (all days = 0)
  activityHeatmap: Array.from({ length: 90 }, (_, i) => {
    const date = new Date(now - (89 - i) * DAY_MS);
    const dateStr = date.toISOString().split("T")[0]!; // Safe: always has date part
    return {
      date: dateStr,
      count: 0,
      level: 0 as 0,
    };
  }),
};

export default mockDashboardStats;
