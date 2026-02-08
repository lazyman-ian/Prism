/**
 * Error handling utilities
 */

/**
 * Format error message for display
 */
export function formatError(error: unknown): string {
  if (error instanceof Error) {
    return error.message;
  }

  if (typeof error === "string") {
    return error;
  }

  return "An unknown error occurred";
}

/**
 * Check if error is a network error
 */
export function isNetworkError(error: unknown): boolean {
  if (error instanceof Error) {
    return (
      error.message.includes("fetch") ||
      error.message.includes("network") ||
      error.message.includes("connection")
    );
  }
  return false;
}

/**
 * Get user-friendly error message
 */
export function getUserFriendlyError(error: unknown): string {
  const message = formatError(error);

  if (isNetworkError(error)) {
    return "Network error. Please check your connection and try again.";
  }

  if (message.includes("timeout")) {
    return "Request timed out. Please try again.";
  }

  if (message.includes("permission")) {
    return "Permission denied. Please check app permissions.";
  }

  return message;
}
