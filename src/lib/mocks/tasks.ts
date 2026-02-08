import type { Task } from "$lib/types/api";

export const mockTasks: Task[] = [
  {
    id: "task-001",
    subject: "Implement dark mode",
    description: "Add dark mode support with theme toggle component",
    status: "completed",
    owner: "claude-sonnet-4",
    blocked_by: [],
    created_at: Date.now() - 604800000, // 7 days ago
    updated_at: Date.now() - 259200000, // 3 days ago
  },
  {
    id: "task-002",
    subject: "Fix authentication bug",
    description: "Users are unable to login after password reset",
    status: "in_progress",
    owner: "claude-sonnet-4",
    blocked_by: [],
    created_at: Date.now() - 172800000, // 2 days ago
    updated_at: Date.now() - 3600000, // 1 hour ago
  },
  {
    id: "task-003",
    subject: "Add unit tests",
    description: "Write unit tests for authentication module",
    status: "pending",
    owner: null,
    blocked_by: ["task-002"],
    created_at: Date.now() - 86400000, // 1 day ago
    updated_at: Date.now() - 86400000,
  },
  {
    id: "task-004",
    subject: "Optimize database queries",
    description: "Improve performance of session list query",
    status: "pending",
    owner: null,
    blocked_by: [],
    created_at: Date.now() - 43200000, // 12 hours ago
    updated_at: Date.now() - 43200000,
  },
  {
    id: "task-005",
    subject: "Update documentation",
    description: "Document new API endpoints in API_CONTRACT.md",
    status: "in_progress",
    owner: "claude-sonnet-4",
    blocked_by: [],
    created_at: Date.now() - 21600000, // 6 hours ago
    updated_at: Date.now() - 1800000, // 30 minutes ago
  },
  {
    id: "task-006",
    subject: "Implement real-time file watcher",
    description: "Add file watcher to detect new sessions in real-time",
    status: "completed",
    owner: "claude-sonnet-4",
    blocked_by: [],
    created_at: Date.now() - 432000000, // 5 days ago
    updated_at: Date.now() - 345600000, // 4 days ago
  },
];
