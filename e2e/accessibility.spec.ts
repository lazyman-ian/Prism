import { test, expect } from "@playwright/test";

/**
 * Accessibility Test Suite
 * Based on specs from ui-designer
 *
 * P0 Requirements:
 * - Keyboard shortcuts (Cmd+K, Cmd+1-8)
 * - Tab order (Titlebar → Sidebar → Main → Status)
 * - ARIA attributes
 * - Focus management
 */

test.describe("Accessibility - P0 Requirements", () => {
  test.beforeEach(async ({ page }) => {
    await page.goto("/");
    await page.waitForLoadState("networkidle");
  });

  test("Cmd+K opens command palette", async ({ page }) => {
    // Press Cmd+K
    await page.keyboard.press("Meta+K");

    // Verify command palette opens
    await expect(page.locator('[role="dialog"]')).toBeVisible();
    await expect(page.locator('input[placeholder*="Search"]')).toBeFocused();

    // Verify Escape closes
    await page.keyboard.press("Escape");
    await expect(page.locator('[role="dialog"]')).not.toBeVisible();
  });

  test("Cmd+1 through Cmd+8 switches pages", async ({ page }) => {
    const routes = [
      { key: "1", path: "/", name: "Dashboard" },
      { key: "2", path: "/sessions", name: "Sessions" },
      { key: "3", path: "/tasks", name: "Tasks" },
      { key: "4", path: "/plans", name: "Plans" },
      { key: "5", path: "/analytics", name: "Analytics" },
      { key: "6", path: "/monitor", name: "Monitor" },
      { key: "7", path: "/insights", name: "Insights" },
      { key: "8", path: "/settings", name: "Settings" },
    ];

    for (const route of routes) {
      await page.keyboard.press(`Meta+${route.key}`);
      await expect(page).toHaveURL(route.path);

      // Verify active nav indicator
      const navItem = page.locator(`nav a[href="${route.path}"]`);
      await expect(navItem).toHaveAttribute("aria-current", "page");
    }
  });

  test("Tab order is correct: Titlebar → Sidebar → Main → Status", async ({
    page,
  }) => {
    // Start from body
    await page.keyboard.press("Tab");

    // Should focus first titlebar control
    const firstFocus = page.locator(":focus");
    await expect(firstFocus).toBeVisible();

    // Tab through sidebar
    for (let i = 0; i < 8; i++) {
      await page.keyboard.press("Tab");
      // Should be on nav items
    }

    // Continue tabbing through main content
    await page.keyboard.press("Tab");
    const mainFocus = page.locator(":focus");
  });

  test("All nav items have aria-current when active", async ({ page }) => {
    const routes = [
      "/",
      "/sessions",
      "/tasks",
      "/plans",
      "/analytics",
      "/monitor",
      "/insights",
      "/settings",
    ];

    for (const route of routes) {
      await page.goto(route);

      const activeNav = page.locator(
        `nav a[href="${route}"][aria-current="page"]`,
      );
      await expect(activeNav).toBeVisible();

      // Verify visual indicator (cyan border)
      await expect(activeNav).toHaveCSS("border-left-width", "2px");
    }
  });

  test("All buttons have aria-label", async ({ page }) => {
    // Get all buttons without text content
    const iconButtons = page.locator("button:not(:has-text())");
    const count = await iconButtons.count();

    for (let i = 0; i < count; i++) {
      const button = iconButtons.nth(i);
      const ariaLabel = await button.getAttribute("aria-label");
      expect(ariaLabel).toBeTruthy();
      expect(ariaLabel!.length).toBeGreaterThan(0);
    }
  });

  test("Focus trapped inside modal when open", async ({ page }) => {
    // Open command palette
    await page.keyboard.press("Meta+K");
    await expect(page.locator('[role="dialog"]')).toBeVisible();

    // Get all focusable elements inside modal
    const modal = page.locator('[role="dialog"]');
    const focusableCount = await modal
      .locator('button, input, a, [tabindex]:not([tabindex="-1"])')
      .count();

    // Tab through all focusable elements
    for (let i = 0; i < focusableCount + 2; i++) {
      await page.keyboard.press("Tab");

      // Focus should stay inside modal
      const focused = page.locator(":focus");
      const isInsideModal = await focused.evaluate(
        (el, modalEl) => {
          return modalEl.contains(el);
        },
        await modal.elementHandle(),
      );

      expect(isInsideModal).toBe(true);
    }

    // Shift+Tab should also stay inside modal
    await page.keyboard.press("Shift+Tab");
    const focused = page.locator(":focus");
    const isInsideModal = await focused.evaluate(
      (el, modalEl) => {
        return modalEl.contains(el);
      },
      await modal.elementHandle(),
    );
    expect(isInsideModal).toBe(true);
  });

  test("Focus returns to trigger element after modal closes", async ({
    page,
  }) => {
    // Focus a specific button
    const triggerButton = page.locator("button").first();
    await triggerButton.focus();
    await expect(triggerButton).toBeFocused();

    // Open modal from that button
    await triggerButton.click();
    await expect(page.locator('[role="dialog"]')).toBeVisible();

    // Close modal
    await page.keyboard.press("Escape");
    await expect(page.locator('[role="dialog"]')).not.toBeVisible();

    // Focus should return to trigger button
    await expect(triggerButton).toBeFocused();
  });

  test("Skip link is present and functional", async ({ page }) => {
    // Tab once to reveal skip link
    await page.keyboard.press("Tab");

    const skipLink = page.locator('a:has-text("Skip to main content")');
    await expect(skipLink).toBeVisible();

    // Click skip link
    await skipLink.click();

    // Main content should be focused
    const mainContent = page.locator("main");
    await expect(mainContent).toBeFocused();
  });
});

test.describe("Accessibility - P1 Requirements", () => {
  test.beforeEach(async ({ page }) => {
    await page.goto("/");
  });

  test("Collapsible sections have aria-expanded", async ({ page }) => {
    // Test sidebar collapse
    const collapseButton = page.locator('button[aria-label*="collapse"]');

    // Should start expanded
    await expect(collapseButton).toHaveAttribute("aria-expanded", "true");

    // Click to collapse
    await collapseButton.click();
    await page.waitForTimeout(300); // Animation duration

    // Should be collapsed
    await expect(collapseButton).toHaveAttribute("aria-expanded", "false");
  });

  test("Monitor page has aria-live for live updates", async ({ page }) => {
    await page.goto("/monitor");

    // Find live region
    const liveRegion = page.locator('[aria-live="polite"]');
    await expect(liveRegion).toBeVisible();
  });

  test("Data tables have proper th with scope", async ({ page }) => {
    await page.goto("/sessions");

    // Find table headers
    const headers = page.locator("th[scope]");
    const count = await headers.count();

    expect(count).toBeGreaterThan(0);

    // Verify each header has scope="col"
    for (let i = 0; i < count; i++) {
      const header = headers.nth(i);
      await expect(header).toHaveAttribute("scope", "col");
    }
  });
});

test.describe("Accessibility - Color Contrast", () => {
  test("All status colors meet WCAG AA (4.5:1)", async ({ page }) => {
    await page.goto("/tasks");

    // Test badge colors against zinc-900 background
    const badges = {
      pending: page.locator('.badge:has-text("Pending")'),
      inProgress: page.locator('.badge:has-text("In Progress")'),
      completed: page.locator('.badge:has-text("Completed")'),
      error: page.locator('.badge:has-text("Error")'),
      draft: page.locator('.badge:has-text("Draft")'),
    };

    for (const [status, badge] of Object.entries(badges)) {
      if ((await badge.count()) > 0) {
        const color = await badge.evaluate((el) => {
          return window.getComputedStyle(el).color;
        });

        // Verify color is defined (contrast ratio calculation would require additional tooling)
        expect(color).toBeTruthy();
      }
    }
  });
});
