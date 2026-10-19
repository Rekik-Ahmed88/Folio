import type { ReactNode } from "react";

/**
 * Wraps routed page content with a subtle fade-in on mount.
 * Re-mounts on every route change (TanStack Router swaps the element),
 * so the animation plays on each tab switch.
 */
export function PageTransition({ children }: { children: ReactNode }) {
  return <div className="page-enter">{children}</div>;
}
