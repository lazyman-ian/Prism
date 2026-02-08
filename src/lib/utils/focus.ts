/**
 * Focus management utilities
 * Handles focus trapping, restoration, and accessibility
 */

const FOCUSABLE_ELEMENTS = [
  "a[href]",
  "button:not([disabled])",
  "textarea:not([disabled])",
  "input:not([disabled])",
  "select:not([disabled])",
  '[tabindex]:not([tabindex="-1"])',
].join(",");

/**
 * Get all focusable elements within a container
 */
export function getFocusableElements(container: HTMLElement): HTMLElement[] {
  return Array.from(
    container.querySelectorAll<HTMLElement>(FOCUSABLE_ELEMENTS),
  );
}

/**
 * Get first focusable element within a container
 */
export function getFirstFocusable(container: HTMLElement): HTMLElement | null {
  const elements = getFocusableElements(container);
  return elements[0] || null;
}

/**
 * Get last focusable element within a container
 */
export function getLastFocusable(container: HTMLElement): HTMLElement | null {
  const elements = getFocusableElements(container);
  return elements[elements.length - 1] || null;
}

/**
 * Create a focus trap within an element (for modals, dialogs)
 * Returns cleanup function
 */
export function createFocusTrap(element: HTMLElement): () => void {
  let previouslyFocused: HTMLElement | null = null;

  // Store previously focused element
  if (document.activeElement instanceof HTMLElement) {
    previouslyFocused = document.activeElement;
  }

  // Focus first element
  const firstFocusable = getFirstFocusable(element);
  if (firstFocusable) {
    firstFocusable.focus();
  }

  // Handle keyboard navigation
  function handleKeydown(e: KeyboardEvent) {
    if (e.key !== "Tab") return;

    const focusableElements = getFocusableElements(element);
    if (focusableElements.length === 0) return;

    const firstElement = focusableElements[0];
    const lastElement = focusableElements[focusableElements.length - 1];

    // Shift+Tab on first element -> go to last
    if (e.shiftKey && document.activeElement === firstElement && lastElement) {
      e.preventDefault();
      lastElement.focus();
    }
    // Tab on last element -> go to first
    else if (
      !e.shiftKey &&
      document.activeElement === lastElement &&
      firstElement
    ) {
      e.preventDefault();
      firstElement.focus();
    }
  }

  element.addEventListener("keydown", handleKeydown);

  // Return cleanup function
  return () => {
    element.removeEventListener("keydown", handleKeydown);

    // Restore focus to previously focused element
    if (previouslyFocused) {
      previouslyFocused.focus();
    }
  };
}

/**
 * Focus element if it exists
 */
export function focusElement(selector: string): void {
  const element = document.querySelector<HTMLElement>(selector);
  if (element) {
    element.focus();
  }
}

/**
 * Move focus to next/previous focusable element
 */
export function moveFocus(direction: "next" | "previous"): void {
  const focusableElements = getFocusableElements(document.body);
  const currentIndex = focusableElements.findIndex(
    (el) => el === document.activeElement,
  );

  if (currentIndex === -1) return;

  const nextIndex =
    direction === "next"
      ? (currentIndex + 1) % focusableElements.length
      : (currentIndex - 1 + focusableElements.length) %
        focusableElements.length;

  focusableElements[nextIndex]?.focus();
}

/**
 * Check if element is focused
 */
export function isFocused(element: HTMLElement): boolean {
  return document.activeElement === element;
}

/**
 * Check if any element within container is focused
 */
export function hasFocusWithin(container: HTMLElement): boolean {
  return container.contains(document.activeElement);
}
