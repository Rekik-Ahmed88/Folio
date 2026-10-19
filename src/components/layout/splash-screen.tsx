import { useEffect, useState } from "react";
import { cn } from "@/lib/utils";

/** How long the mark stays on screen before it fades away. */
const SHOW_MS = 1500;
const EXIT_MS = 450;

export function SplashScreen({ onDone }: { onDone: () => void }) {
  const [exiting, setExiting] = useState(false);

  useEffect(() => {
    const exit = setTimeout(() => setExiting(true), SHOW_MS);
    const done = setTimeout(onDone, SHOW_MS + EXIT_MS);
    return () => {
      clearTimeout(exit);
      clearTimeout(done);
    };
  }, [onDone]);

  return (
    <div
      aria-hidden
      className={cn(
        "fixed inset-0 z-[100] flex items-center justify-center bg-background",
        exiting ? "splash-exit" : "splash",
      )}
    >
      <div className="flex flex-col items-center gap-4">
        <div className="splash-mark relative flex size-16 items-center justify-center">
          <span className="splash-glow absolute inset-0 rounded-2xl bg-income/20 blur-xl" />
          <svg
            xmlns="http://www.w3.org/2000/svg"
            viewBox="0 0 32 32"
            className="relative size-16"
          >
            <rect width="32" height="32" rx="8" fill="var(--color-card)" />
            <rect
              x="8"
              y="6"
              width="16"
              height="20"
              rx="2.5"
              fill="var(--color-foreground)"
            />
            <path d="M19 6h5v5L19 6Z" fill="var(--color-income)" />
          </svg>
        </div>
        <p className="splash-word font-serif text-sm tracking-tight text-muted-foreground">
          Folio
        </p>
        <div className="splash-track h-0.5 w-24 overflow-hidden rounded-full bg-accent">
          <span className="block size-full origin-left rounded-full bg-foreground/60" />
        </div>
      </div>
    </div>
  );
}
