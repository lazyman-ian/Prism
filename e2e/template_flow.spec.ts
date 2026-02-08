import { test, expect } from "@playwright/test";

/**
 * E2E Test Template
 *
 * Usage:
 * 1. Copy this file to e2e/<feature>-flow.spec.ts
 * 2. Update test descriptions and steps
 * 3. Follow user journey patterns
 */

test.describe("Feature Flow", () => {
  test.beforeEach(async ({ page }) => {
    // Navigate to app
    await page.goto("/");
    // Wait for app to load
    await page.waitForLoadState("networkidle");
  });

  test("completes happy path user journey", async ({ page }) => {
    // Step 1: Navigate to feature
    await page.click("text=Feature Name");
    await expect(page).toHaveURL(/\/feature/);

    // Step 2: Interact with UI
    await page.fill('input[placeholder="Search"]', "test query");
    await page.click('button:has-text("Submit")');

    // Step 3: Verify results
    await expect(page.locator(".result-item")).toBeVisible();
    await expect(page.locator(".result-item")).toContainText(
      "Expected content",
    );
  });

  test("handles error state gracefully", async ({ page }) => {
    // Trigger error condition
    await page.route("**/api/**", (route) => {
      route.fulfill({
        status: 500,
        body: JSON.stringify({ error: "Internal server error" }),
      });
    });

    // Perform action
    await page.click('button:has-text("Submit")');

    // Verify error handling
    await expect(page.locator(".error-message")).toBeVisible();
    await expect(page.locator(".error-message")).toContainText(
      "Something went wrong",
    );
  });

  test("handles loading state", async ({ page }) => {
    // Slow down API response
    await page.route("**/api/**", async (route) => {
      await new Promise((resolve) => setTimeout(resolve, 2000));
      await route.continue();
    });

    // Perform action
    await page.click('button:has-text("Load Data")');

    // Verify loading indicator
    await expect(page.locator(".loading-spinner")).toBeVisible();

    // Wait for completion
    await expect(page.locator(".loading-spinner")).not.toBeVisible({
      timeout: 5000,
    });
  });

  test("keyboard navigation works", async ({ page }) => {
    // Focus first element
    await page.keyboard.press("Tab");

    // Verify focus
    const focusedElement = await page.locator(":focus");
    await expect(focusedElement).toBeVisible();

    // Navigate with arrow keys
    await page.keyboard.press("ArrowDown");
    await page.keyboard.press("Enter");

    // Verify action triggered
    await expect(page.locator(".selected-item")).toBeVisible();
  });

  test("meets performance requirements", async ({ page }) => {
    const startTime = Date.now();

    // Perform action
    await page.click('button:has-text("Load Data")');
    await page.waitForSelector(".data-loaded");

    const endTime = Date.now();
    const duration = endTime - startTime;

    // Assert performance target (< 1s for example)
    expect(duration).toBeLessThan(1000);
  });
});
