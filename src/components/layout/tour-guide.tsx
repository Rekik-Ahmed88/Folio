import { X } from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import { Button } from "@/components/ui/button";
import { cn } from "@/lib/utils";

type Step = {
  /** `data-tour` value to spotlight; omit for a centered, full-screen card. */
  target?: string;
  title: string;
  body: string;
};

const STEPS: Step[] = [
  {
    title: "Welcome to Folio",
    body: "A calm place to keep track of your money. Let me show you around — it takes about a minute.",
  },
  {
    target: "overview",
    title: "Overview",
    body: "Your dashboard: balance, cashflow, and where your money goes this month.",
  },
  {
    target: "activity",
    title: "Activity",
    body: "Every transaction, with search and filters. Tap any row to edit it.",
  },
  {
    target: "budgets",
    title: "Budgets",
    body: "Set a limit per category and watch it hold as you spend through the month.",
  },
  {
    target: "insights",
    title: "Insights",
    body: "Trends and patterns across your spending, month over month.",
  },
  {
    target: "add",
    title: "Add a transaction",
    body: "Log income or an expense in one tap. This is where most of your time goes.",
  },
  {
    target: "settings",
    title: "Settings",
    body: "Theme, account sync, and data tools — export, import, and restore the demo.",
  },
  {
    title: "You're all set",
    body: "Start by adding a transaction, or explore the demo data. Enjoy Folio.",
  },
];

const TOUR_KEY = "folio-tour-seen";
const TOUR_EVENT = "folio:start-tour";

/**
 * First-run guided tour. Spotlights a `data-tour` element and explains it in a
 * centered card. Runs once (remembered in localStorage) and can be re-triggered
 * by dispatching the `folio:start-tour` window event.
 */
export function TourGuide({ ready = true }: { ready?: boolean }) {
  const [active, setActive] = useState(false);
  const [step, setStep] = useState(0);
  const [rect, setRect] = useState<DOMRect | null>(null);

  useEffect(() => {
    // Only start once the splash has cleared, so the tour never pops up
    // before/around the splash screen.
    if (!ready) return;
    if (!localStorage.getItem(TOUR_KEY)) setActive(true);
    const onStart = () => {
      setStep(0);
      setActive(true);
    };
    window.addEventListener(TOUR_EVENT, onStart);
    return () => window.removeEventListener(TOUR_EVENT, onStart);
  }, [ready]);

  const current = STEPS[step];

  useEffect(() => {
    if (!active || !current.target) {
      setRect(null);
      return;
    }
    const update = () => {
      const els = Array.from(
        document.querySelectorAll<HTMLElement>(`[data-tour="${current.target}"]`),
      );
      const visible = els.find((el) => {
        const r = el.getBoundingClientRect();
        return r.width > 0 && r.height > 0;
      });
      setRect(visible ? visible.getBoundingClientRect() : null);
    };
    update();
    window.addEventListener("resize", update);
    window.addEventListener("scroll", update, true);
    return () => {
      window.removeEventListener("resize", update);
      window.removeEventListener("scroll", update, true);
    };
  }, [active, current.target]);

  const finish = useCallback(() => {
    localStorage.setItem(TOUR_KEY, "1");
    setActive(false);
    setStep(0);
  }, []);

  if (!active) return null;

  const last = step === STEPS.length - 1;

  return (
    <div className="fixed inset-0 z-50" role="dialog" aria-modal="true" aria-label="Folio tour">
      {rect ? (
        <div
          className="pointer-events-none fixed rounded-lg transition-all duration-300 ease-out"
          style={{
            top: rect.top - 6,
            left: rect.left - 6,
            width: rect.width + 12,
            height: rect.height + 12,
            border: "2px solid var(--color-chart)",
            boxShadow: "0 0 0 9999px rgba(0,0,0,0.55)",
          }}
        />
      ) : (
        <div className="fixed inset-0 bg-black/55" />
      )}

      <div
        className={cn(
          "fixed left-1/2 top-1/2 w-[min(92vw,22rem)] -translate-x-1/2 -translate-y-1/2",
          "rounded-xl border border-border bg-card p-5 text-card-foreground shadow-2xl",
          "transition-all duration-300 ease-out",
        )}
      >
        <div className="flex items-start justify-between gap-3">
          <h2 className="text-base font-semibold">{current.title}</h2>
          <Button
            type="button"
            variant="ghost"
            size="icon-sm"
            onClick={finish}
            aria-label="Skip tour"
          >
            <X className="size-4" />
          </Button>
        </div>
        <p className="mt-2 text-sm leading-relaxed text-muted-foreground">
          {current.body}
        </p>
        <div className="mt-5 flex items-center justify-between">
          <span className="text-xs tabular-nums text-muted-foreground">
            {step + 1} / {STEPS.length}
          </span>
          <div className="flex items-center gap-2">
            {step > 0 && (
              <Button
                type="button"
                variant="ghost"
                size="sm"
                onClick={() => setStep((s) => Math.max(0, s - 1))}
              >
                Back
              </Button>
            )}
            <Button
              type="button"
              size="sm"
              onClick={() => (last ? finish() : setStep((s) => s + 1))}
            >
              {last ? "Start using Folio" : "Next"}
            </Button>
          </div>
        </div>
      </div>
    </div>
  );
}
