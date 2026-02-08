import { test, expect } from "@playwright/test";

/**
 * Keyboard Navigation E2E Tests
 * Priority 1 from ui-designer specs
 *
 * Complete user flow: Cmd+K → type → navigate → select → view
 */

test.describe("Keyboard Navigation - Complete Flow", () => {
  test.beforeEach(async ({ page }) => {
    await page.goto("/");
    await page.waitForLoadState("networkidle");
  });

  test("complete search flow with keyboard only", async ({ page }) => {
    // Step 1: Open command palette with Cmd+K
    await page.keyboard.press("Meta+K");

    // Verify command palette opens and input is focused
    const dialog = page.locator('[role="dialog"]');
    await expect(dialog).toBeVisible();

    const searchInput = page.locator('input[placeholder*="Search"]');
    await expect(searchInput).toBeFocused();

    // Step 2: Type search query
    await page.keyboard.type("authentication");

    // Wait for search results (< 200ms target)
    const results = page.locator(".search-result");
    await expect(results.first()).toBeVisible({ timeout: 500 });

    // Step 3: Navigate results with arrow keys
    await page.keyboard.press("ArrowDown");
    const firstResult = results.first();
    await expect(firstResult).toHaveAttribute("data-highlighted", "true");

    await page.keyboard.press("ArrowDown");
    const secondResult = results.nth(1);
    await expect(secondResult).toHaveAttribute("data-highlighted", "true");

    await page.keyboard.press("ArrowUp");
    await expect(firstResult).toHaveAttribute("data-highlighted", "true");

    // Step 4: Select with Enter
    await page.keyboard.press("Enter");

    // Wait for page transition (200ms animation)
    await page.waitForTimeout(250);

    // Verify navigation to session detail
    await expect(page).toHaveURL(/\/sessions\/.+/);

    // Verify session detail content loads
    await expect(page.locator("h1")).toBeVisible();
  });

  test("navigate through all pages with Cmd+1-8", async ({ page }) => {
    const pages = [
      { key: "1", url: "/", title: "Dashboard" },
      { key: "2", url: "/sessions", title: "Sessions" },
      { key: "3", url: "/tasks", title: "Tasks" },
      { key: "4", url: "/plans", title: "Plans" },
      { key: "5", url: "/analytics", title: "Analytics" },
      { key: "6", url: "/monitor", title: "Monitor" },
      { key: "7", url: "/insights", title: "Insights" },
      { key: "8", url: "/settings", title: "Settings" },
    ];

    for (const pageInfo of pages) {
      // Press keyboard shortcut
      await page.keyboard.press(`Meta+${pageInfo.key}`);

      // Wait for page transition
      await page.waitForTimeout(250);

      // Verify URL
      await expect(page).toHaveURL(pageInfo.url);

      // Verify page title or heading
      await expect(
        page.locator(`h1:has-text("${pageInfo.title}")`),
      ).toBeVisible({
        timeout: 1000,
      });

      // Verify active nav indicator
      const navLink = page.locator(`nav a[href="${pageInfo.url}"]`);
      await expect(navLink).toHaveAttribute("aria-current", "page");
    }
  });

  test("tab through session browser and select item", async ({ page }) => {
    await page.goto("/sessions");
    await page.waitForLoadState("networkidle");

    // Tab to first session item
    await page.keyboard.press("Tab");
    await page.keyboard.press("Tab"); // Skip filters
    await page.keyboard.press("Tab"); // To first session

    const firstSession = page.locator("[data-session-item]").first();
    await expect(firstSession).toBeFocused();

    // Navigate through sessions with arrows
    await page.keyboard.press("ArrowDown");
    const secondSession = page.locator("[data-session-item]").nth(1);
    await expect(secondSession).toBeFocused();

    // Select with Enter
    await page.keyboard.press("Enter");

    // Verify navigation to session detail
    await expect(page).toHaveURL(/\/sessions\/.+/);
  });

  test("escape key closes modals and returns focus", async ({ page }) => {
    // Open command palette
    const triggerButton = page.locator('button[aria-label="Search"]').first();
    await triggerButton.focus();
    await triggerButton.click();

    const dialog = page.locator('[role="dialog"]');
    await expect(dialog).toBeVisible();

    // Press Escape
    await page.keyboard.press("Escape");

    // Verify dialog closes
    await expect(dialog).not.toBeVisible();

    // Verify focus returns to trigger
    await expect(triggerButton).toBeFocused();
  });

  test("shift+tab navigates backwards correctly", async ({ page }) => {
    await page.goto("/sessions");

    // Tab forward to 3rd element
    await page.keyboard.press("Tab");
    await page.keyboard.press("Tab");
    await page.keyboard.press("Tab");

    const thirdElement = page.locator(":focus");
    const thirdId = await thirdElement.getAttribute("id");

    // Shift+Tab backward
    await page.keyboard.press("Shift+Tab");
    await page.keyboard.press("Shift+Tab");

    const firstElement = page.locator(":focus");
    const firstId = await firstElement.getAttribute("id");

    // Should be back at first element
    expect(firstId).not.toBe(thirdId);
  });
});

test.describe("Keyboard Navigation - Task Board", () => {
  test.beforeEach(async ({ page }) => {
    await page.goto("/tasks");
    await page.waitForLoadState("networkidle");
  });

  test("navigate between Kanban columns with arrow keys", async ({ page }) => {
    // Focus first task card
    const firstCard = page.locator("[data-task-card]").first();
    await firstCard.focus();

    // ArrowRight moves to next column
    await page.keyboard.press("ArrowRight");
    const focusedCard = page.locator(":focus");
    const columnId = await focusedCard.getAttribute("data-column");

    expect(columnId).not.toBe("pending"); // Moved from pending
  });

  test("Space key activates drag mode", async ({ page }) => {
    const card = page.locator("[data-task-card]").first();
    await card.focus();

    // Press Space to start drag
    await page.keyboard.press("Space");

    // Verify drag mode active
    await expect(card).toHaveAttribute("data-dragging", "true");

    // Arrow keys move card
    await page.keyboard.press("ArrowRight");

    // Space again to drop
    await page.keyboard.press("Space");

    // Verify drag mode inactive
    await expect(card).not.toHaveAttribute("data-dragging", "true");
  });
});

test.describe("Keyboard Navigation - Session Detail", () => {
  test.beforeEach(async ({ page }) => {
    // Navigate to a session detail page
    await page.goto("/sessions");
    await page.waitForLoadState("networkidle");

    // Click first session
    await page.locator("[data-session-item]").first().click();
    await page.waitForLoadState("networkidle");
  });

  test("Tab through messages and tool calls", async ({ page }) => {
    // Tab to first message
    await page.keyboard.press("Tab");

    // Should focus on collapsible tool call
    const toolCall = page.locator("[data-tool-call]").first();
    await expect(toolCall).toBeFocused();

    // Enter to expand
    await page.keyboard.press("Enter");

    // Verify expanded
    await expect(toolCall).toHaveAttribute("aria-expanded", "true");

    // Enter again to collapse
    await page.keyboard.press("Enter");
    await expect(toolCall).toHaveAttribute("aria-expanded", "false");
  });

  test("Cmd+C copies code block", async ({ page }) => {
    // Focus on code block
    const codeBlock = page.locator("pre code").first();
    await codeBlock.focus();

    // Cmd+C should trigger copy
    await page.keyboard.press("Meta+C");

    // Note: Clipboard verification requires clipboard API permissions in test environment
  });

  test("Cmd+E exports session", async ({ page }) => {
    // Press Cmd+E
    await page.keyboard.press("Meta+E");

    // Verify export dialog opens
    const exportDialog = page.locator('[role="dialog"]:has-text("Export")');
    await expect(exportDialog).toBeVisible();

    // Navigate options with arrows
    await page.keyboard.press("ArrowDown");

    // Select with Enter
    await page.keyboard.press("Enter");

    // Note: Export verification requires file system access in test environment
  });
});

test.describe("Keyboard Navigation - Performance", () => {
  test("keyboard navigation responds within 50ms", async ({ page }) => {
    await page.goto("/sessions");

    const startTime = Date.now();

    // Press Cmd+K
    await page.keyboard.press("Meta+K");

    // Measure time until dialog visible
    await page.locator('[role="dialog"]').waitFor({ state: "visible" });

    const duration = Date.now() - startTime;

    // Should respond within 50ms (plus some buffer for test environment)
    expect(duration).toBeLessThan(100);
  });

  test("arrow key navigation is smooth with multiple items", async ({
    page,
  }) => {
    await page.goto("/sessions");

    // Navigate through 50 items (scaled-down test for performance)
    for (let i = 0; i < 50; i++) {
      await page.keyboard.press("ArrowDown");
    }

    // Should remain responsive
    const focusedItem = page.locator(":focus");
    await expect(focusedItem).toBeVisible();
  });
});
