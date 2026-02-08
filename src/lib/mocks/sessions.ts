import type {
  SessionSummary,
  Session,
  Message,
  ToolUse,
} from "$lib/types/backend";

/**
 * Mock session data for development
 *
 * Covers scenarios:
 * - Different projects (ios, android, web)
 * - Various durations (quick tasks, long sessions)
 * - Different tool usage patterns
 * - Edge cases (empty sessions, failed sessions)
 */

const now = Date.now();
const DAY_MS = 24 * 60 * 60 * 1000;
const HOUR_MS = 60 * 60 * 1000;
const MIN_MS = 60 * 1000;

// ============================================================================
// Session Summaries (for list views)
// ============================================================================

export const mockSessionSummaries: SessionSummary[] = [
  {
    id: "session-001",
    project_name: "housesigma-ios-native",
    project_path: "/home/user/projects/housesigma-ios-native",
    git_branch: "feature/map-view",
    started_at: now - 2 * HOUR_MS,
    ended_at: now - 1 * HOUR_MS,
    duration_ms: 1 * HOUR_MS,
    message_count: 45,
    user_message_count: 12,
    tool_use_count: 33,
    claude_version: "claude-sonnet-4-5",
    top_tools: ["Read", "Edit", "Bash"],
  },
  {
    id: "session-002",
    project_name: "housesigma-android-native",
    project_path: "/home/user/projects/housesigma-android-native",
    git_branch: "fix/memory-leak",
    started_at: now - DAY_MS - 3 * HOUR_MS,
    ended_at: now - DAY_MS - 2 * HOUR_MS,
    duration_ms: 1 * HOUR_MS,
    message_count: 28,
    user_message_count: 8,
    tool_use_count: 20,
    claude_version: "claude-sonnet-4-5",
    top_tools: ["Read", "Grep", "Edit"],
  },
  {
    id: "session-003",
    project_name: "claude-session-manage",
    project_path: "/home/user/projects/ai-dev-studio",
    git_branch: "main",
    started_at: now - 30 * MIN_MS,
    ended_at: null, // Still running
    duration_ms: null,
    message_count: 15,
    user_message_count: 5,
    tool_use_count: 10,
    claude_version: "claude-sonnet-4-5",
    top_tools: ["Write", "Edit", "Read"],
  },
  {
    id: "session-004",
    project_name: "housesigma-web",
    project_path: "/home/user/projects/housesigma-web",
    git_branch: "refactor/components",
    started_at: now - 2 * DAY_MS,
    ended_at: now - 2 * DAY_MS + 45 * MIN_MS,
    duration_ms: 45 * MIN_MS,
    message_count: 32,
    user_message_count: 10,
    tool_use_count: 22,
    claude_version: "claude-opus-4-6",
    top_tools: ["Edit", "Read", "Glob"],
  },
  {
    id: "session-005",
    project_name: "housesigma-ios-native",
    project_path: "/home/user/projects/housesigma-ios-native",
    git_branch: "feature/dark-mode",
    started_at: now - 3 * DAY_MS,
    ended_at: now - 3 * DAY_MS + 2 * HOUR_MS,
    duration_ms: 2 * HOUR_MS,
    message_count: 67,
    user_message_count: 18,
    tool_use_count: 49,
    claude_version: "claude-sonnet-4-5",
    top_tools: ["Edit", "Read", "Bash"],
  },
  {
    id: "session-006",
    project_name: "housesigma-android-native",
    project_path: "/home/user/projects/housesigma-android-native",
    git_branch: "feat/notifications",
    started_at: now - 4 * DAY_MS,
    ended_at: now - 4 * DAY_MS + 90 * MIN_MS,
    duration_ms: 90 * MIN_MS,
    message_count: 54,
    user_message_count: 15,
    tool_use_count: 39,
    claude_version: "claude-sonnet-4-5",
    top_tools: ["Write", "Edit", "Bash"],
  },
  {
    id: "session-007",
    project_name: "api-service",
    project_path: "/home/user/projects/api-service",
    git_branch: "feat/graphql",
    started_at: now - 5 * DAY_MS,
    ended_at: now - 5 * DAY_MS + 3 * HOUR_MS,
    duration_ms: 3 * HOUR_MS,
    message_count: 89,
    user_message_count: 22,
    tool_use_count: 67,
    claude_version: "claude-opus-4-6",
    top_tools: ["Read", "Edit", "Task"],
  },
  {
    id: "session-008",
    project_name: "housesigma-web",
    project_path: "/home/user/projects/housesigma-web",
    git_branch: "fix/performance",
    started_at: now - 7 * DAY_MS,
    ended_at: now - 7 * DAY_MS + 1 * HOUR_MS,
    duration_ms: 1 * HOUR_MS,
    message_count: 38,
    user_message_count: 11,
    tool_use_count: 27,
    claude_version: "claude-sonnet-4-5",
    top_tools: ["Read", "Grep", "Edit"],
  },
  {
    id: "session-009",
    project_name: "data-pipeline",
    project_path: "/home/user/projects/data-pipeline",
    git_branch: "feat/etl-v2",
    started_at: now - 10 * DAY_MS,
    ended_at: now - 10 * DAY_MS + 4 * HOUR_MS,
    duration_ms: 4 * HOUR_MS,
    message_count: 112,
    user_message_count: 28,
    tool_use_count: 84,
    claude_version: "claude-opus-4-6",
    top_tools: ["Bash", "Read", "Write"],
  },
  {
    id: "session-010",
    project_name: "housesigma-ios-native",
    project_path: "/home/user/projects/housesigma-ios-native",
    git_branch: "fix/crash-ios17",
    started_at: now - 14 * DAY_MS,
    ended_at: now - 14 * DAY_MS + 30 * MIN_MS,
    duration_ms: 30 * MIN_MS,
    message_count: 22,
    user_message_count: 7,
    tool_use_count: 15,
    claude_version: "claude-sonnet-4-5",
    top_tools: ["Read", "Edit"],
  },
  // Edge case: Very short session (< 5 min)
  {
    id: "session-011",
    project_name: "quick-fix",
    project_path: "/home/user/projects/quick-fix",
    git_branch: "hotfix/typo",
    started_at: now - 15 * DAY_MS,
    ended_at: now - 15 * DAY_MS + 2 * MIN_MS,
    duration_ms: 2 * MIN_MS,
    message_count: 4,
    user_message_count: 2,
    tool_use_count: 2,
    claude_version: "claude-haiku-4-5",
    top_tools: ["Edit"],
  },
  // Edge case: Very long session (> 5 hours)
  {
    id: "session-012",
    project_name: "major-refactor",
    project_path: "/home/user/projects/major-refactor",
    git_branch: "refactor/architecture",
    started_at: now - 20 * DAY_MS,
    ended_at: now - 20 * DAY_MS + 6 * HOUR_MS,
    duration_ms: 6 * HOUR_MS,
    message_count: 234,
    user_message_count: 45,
    tool_use_count: 189,
    claude_version: "claude-opus-4-6",
    top_tools: ["Edit", "Read", "Bash"],
  },
  // Edge case: No branch (detached HEAD)
  {
    id: "session-013",
    project_name: "experiment",
    project_path: "/home/user/projects/experiment",
    git_branch: null,
    started_at: now - 25 * DAY_MS,
    ended_at: now - 25 * DAY_MS + 20 * MIN_MS,
    duration_ms: 20 * MIN_MS,
    message_count: 12,
    user_message_count: 4,
    tool_use_count: 8,
    claude_version: "claude-sonnet-4-5",
    top_tools: ["Bash", "Read"],
  },
  // Edge case: Empty session (just started, no activity)
  {
    id: "session-014",
    project_name: "new-project",
    project_path: "/home/user/projects/new-project",
    git_branch: "main",
    started_at: now - 5 * MIN_MS,
    ended_at: null,
    duration_ms: null,
    message_count: 0,
    user_message_count: 0,
    tool_use_count: 0,
    claude_version: "claude-sonnet-4-5",
    top_tools: [],
  },
];

// ============================================================================
// Full Session Details (for detail views)
// ============================================================================

const createMockMessages = (sessionId: string, count: number): Message[] => {
  const messages: Message[] = [];
  const baseTime = now - 2 * HOUR_MS;

  for (let i = 0; i < count; i++) {
    if (i % 4 === 0) {
      // User message
      messages.push({
        id: `msg-${sessionId}-${i}`,
        session_id: sessionId,
        parent_id: i > 0 ? `msg-${sessionId}-${i - 1}` : null,
        type: "user",
        timestamp: baseTime + i * 2 * MIN_MS,
        content: `User message ${i + 1}`,
        tool_name: null,
      });
    } else if (i % 4 === 1) {
      // Assistant response
      messages.push({
        id: `msg-${sessionId}-${i}`,
        session_id: sessionId,
        parent_id: `msg-${sessionId}-${i - 1}`,
        type: "assistant",
        timestamp: baseTime + i * 2 * MIN_MS,
        content: `Assistant response ${i + 1}`,
        tool_name: null,
      });
    } else if (i % 4 === 2) {
      // Tool use
      const tools = ["Read", "Write", "Edit", "Bash", "Grep"];
      messages.push({
        id: `msg-${sessionId}-${i}`,
        session_id: sessionId,
        parent_id: `msg-${sessionId}-${i - 1}`,
        type: "tool-use",
        timestamp: baseTime + i * 2 * MIN_MS,
        content: null,
        tool_name: tools[Math.floor(Math.random() * tools.length)] ?? null,
      });
    } else {
      // Progress message
      messages.push({
        id: `msg-${sessionId}-${i}`,
        session_id: sessionId,
        parent_id: `msg-${sessionId}-${i - 1}`,
        type: "progress",
        timestamp: baseTime + i * 2 * MIN_MS,
        content: "Processing...",
        tool_name: null,
      });
    }
  }

  return messages;
};

const createMockToolUses = (sessionId: string, count: number): ToolUse[] => {
  const tools: ToolUse[] = [];
  const baseTime = now - 2 * HOUR_MS;
  const toolNames = [
    "Read",
    "Write",
    "Edit",
    "Bash",
    "Glob",
    "Grep",
    "Task",
    "WebSearch",
  ];

  for (let i = 0; i < count; i++) {
    const toolName = toolNames[i % toolNames.length] ?? "Read";
    tools.push({
      id: i + 1,
      session_id: sessionId,
      tool_name: toolName,
      timestamp: baseTime + i * 3 * MIN_MS,
      duration_ms: Math.floor(Math.random() * 5000) + 100,
      input_preview: `Input for ${toolName}...`,
      success: Math.random() > 0.1, // 90% success rate
    });
  }

  return tools;
};

export const mockSessions: Session[] = [
  {
    id: "session-001",
    project_name: "housesigma-ios-native",
    project_path: "/home/user/projects/housesigma-ios-native",
    git_branch: "feature/map-view",
    started_at: now - 2 * HOUR_MS,
    ended_at: now - 1 * HOUR_MS,
    duration_ms: 1 * HOUR_MS,
    claude_version: "claude-sonnet-4-5",
    messages: createMockMessages("session-001", 45),
    tool_uses: createMockToolUses("session-001", 33),
    file_changes: [
      "src/views/MapView.swift",
      "src/controllers/MapViewController.swift",
      "src/models/MapPin.swift",
    ],
  },
  {
    id: "session-002",
    project_name: "housesigma-android-native",
    project_path: "/home/user/projects/housesigma-android-native",
    git_branch: "fix/memory-leak",
    started_at: now - DAY_MS - 3 * HOUR_MS,
    ended_at: now - DAY_MS - 2 * HOUR_MS,
    duration_ms: 1 * HOUR_MS,
    claude_version: "claude-sonnet-4-5",
    messages: createMockMessages("session-002", 28),
    tool_uses: createMockToolUses("session-002", 20),
    file_changes: [
      "app/src/main/java/com/housesigma/ListAdapter.kt",
      "app/src/main/java/com/housesigma/ImageCache.kt",
    ],
  },
  {
    id: "session-003",
    project_name: "claude-session-manage",
    project_path: "/home/user/projects/ai-dev-studio",
    git_branch: "main",
    started_at: now - 30 * MIN_MS,
    ended_at: null,
    duration_ms: null,
    claude_version: "claude-sonnet-4-5",
    messages: createMockMessages("session-003", 15),
    tool_uses: createMockToolUses("session-003", 10),
    file_changes: ["src/lib/mocks/sessions.ts", "src/lib/types/backend.ts"],
  },
];

export default mockSessionSummaries;
