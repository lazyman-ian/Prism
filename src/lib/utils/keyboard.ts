/**
 * Keyboard shortcuts manager
 * Handles global keyboard shortcuts with platform detection
 */

export interface Shortcut {
  key: string;
  ctrl?: boolean;
  alt?: boolean;
  shift?: boolean;
  meta?: boolean; // Cmd on Mac, Win on Windows
  handler: (e: KeyboardEvent) => void;
  description?: string;
}

export class KeyboardManager {
  private shortcuts: Shortcut[] = [];
  private isInitialized = false;

  /**
   * Register a keyboard shortcut
   */
  register(shortcut: Shortcut): void {
    this.shortcuts.push(shortcut);
  }

  /**
   * Unregister a keyboard shortcut
   */
  unregister(key: string): void {
    this.shortcuts = this.shortcuts.filter((s) => s.key !== key);
  }

  /**
   * Initialize keyboard event listener
   */
  init(): () => void {
    if (this.isInitialized) {
      return () => {};
    }

    const handleKeydown = (e: KeyboardEvent) => {
      for (const shortcut of this.shortcuts) {
        if (this.matches(e, shortcut)) {
          e.preventDefault();
          shortcut.handler(e);
          break;
        }
      }
    };

    window.addEventListener("keydown", handleKeydown);
    this.isInitialized = true;

    // Return cleanup function
    return () => {
      window.removeEventListener("keydown", handleKeydown);
      this.isInitialized = false;
    };
  }

  /**
   * Check if event matches shortcut
   */
  private matches(e: KeyboardEvent, shortcut: Shortcut): boolean {
    // Check key
    if (e.key.toLowerCase() !== shortcut.key.toLowerCase()) {
      return false;
    }

    // Check modifiers
    const ctrlPressed = e.ctrlKey;
    const altPressed = e.altKey;
    const shiftPressed = e.shiftKey;
    const metaPressed = e.metaKey;

    const ctrlMatch =
      shortcut.ctrl === undefined || shortcut.ctrl === ctrlPressed;
    const altMatch = shortcut.alt === undefined || shortcut.alt === altPressed;
    const shiftMatch =
      shortcut.shift === undefined || shortcut.shift === shiftPressed;
    const metaMatch =
      shortcut.meta === undefined || shortcut.meta === metaPressed;

    return ctrlMatch && altMatch && shiftMatch && metaMatch;
  }

  /**
   * Get all registered shortcuts
   */
  getShortcuts(): Shortcut[] {
    return [...this.shortcuts];
  }

  /**
   * Clear all shortcuts
   */
  clear(): void {
    this.shortcuts = [];
  }
}

/**
 * Platform detection
 */
export const isMac =
  typeof navigator !== "undefined" &&
  /Mac|iPhone|iPad|iPod/.test(navigator.platform);

/**
 * Format shortcut for display
 * @example formatShortcut({ key: 'k', meta: true }) => '⌘K' (Mac) or 'Ctrl+K' (Windows)
 */
export function formatShortcut(shortcut: Shortcut): string {
  const parts: string[] = [];

  if (shortcut.ctrl) parts.push(isMac ? "⌃" : "Ctrl");
  if (shortcut.alt) parts.push(isMac ? "⌥" : "Alt");
  if (shortcut.shift) parts.push(isMac ? "⇧" : "Shift");
  if (shortcut.meta) parts.push(isMac ? "⌘" : "Win");

  parts.push(shortcut.key.toUpperCase());

  return parts.join(isMac ? "" : "+");
}

// Global instance
export const keyboardManager = new KeyboardManager();
