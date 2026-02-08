import type { Plan } from "$lib/types/api";

export const mockPlans: Plan[] = [
  {
    id: "plan-001",
    title: "Phase 1: Project Scaffolding",
    status: "completed",
    created_at: Date.now() - 1209600000, // 14 days ago
    updated_at: Date.now() - 864000000, // 10 days ago
    content: `# Phase 1: Project Scaffolding

## Objective
Set up Tauri 2 + SvelteKit 5 project with custom titlebar and navigation.

## Tasks
- [x] Initialize Tauri project
- [x] Set up SvelteKit with adapter-static
- [x] Create custom titlebar
- [x] Implement collapsible sidebar

## Status
Completed`,
    file_path: "thoughts/shared/plans/PLAN-2026-01-24-phase1.md",
  },
  {
    id: "plan-002",
    title: "Phase 2: Rust Backend - Data Layer",
    status: "completed",
    created_at: Date.now() - 864000000, // 10 days ago
    updated_at: Date.now() - 432000000, // 5 days ago
    content: `# Phase 2: Rust Backend - Data Layer

## Objective
Implement JSONL parser, SQLite indexing, and Tantivy full-text search.

## Tasks
- [x] JSONL parser
- [x] SQLite schema and indexing
- [x] Tantivy full-text search engine
- [x] File watcher implementation

## Status
Completed`,
    file_path: "thoughts/shared/plans/PLAN-2026-01-28-phase2.md",
  },
  {
    id: "plan-003",
    title: "Phase 3: Frontend Layout & Navigation",
    status: "in_progress",
    created_at: Date.now() - 172800000, // 2 days ago
    updated_at: Date.now() - 3600000, // 1 hour ago
    content: `# Phase 3: Frontend Layout & Navigation

## Objective
Implement UI/UX design with shadcn-svelte components.

## Tasks
- [x] UI/UX design specs
- [ ] Session browser
- [ ] Session detail view
- [ ] Task kanban board
- [ ] Analytics dashboard

## Status
In Progress - UI/UX design completed, implementing components`,
    file_path: "thoughts/shared/plans/PLAN-2026-02-05-phase3.md",
  },
  {
    id: "plan-004",
    title: "Authentication Module",
    status: "approved",
    created_at: Date.now() - 86400000, // 1 day ago
    updated_at: Date.now() - 43200000, // 12 hours ago
    content: `# Authentication Module

## Objective
Implement secure user authentication with JWT tokens.

## Tasks
- [ ] JWT generation and validation
- [ ] Login/logout endpoints
- [ ] Password reset flow
- [ ] Session management

## Status
Approved - Ready for implementation`,
    file_path: "thoughts/shared/plans/PLAN-2026-02-06-auth.md",
  },
];
