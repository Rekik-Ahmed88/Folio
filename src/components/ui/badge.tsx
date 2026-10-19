import type { HTMLAttributes } from "react";
import { cn } from "@/lib/utils";

const BASE =
  "inline-flex items-center rounded-full px-2.5 py-0.5 text-xs font-medium";

const VARIANTS: Record<string, string> = {
  default: "bg-accent text-accent-foreground",
  income: "bg-income/15 text-income",
  expense: "bg-expense/15 text-expense",
  outline: "shadow-[var(--shadow-border)] text-muted-foreground",
};

type Variant = keyof typeof VARIANTS;

function badgeVariants({ variant = "default" }: { variant?: Variant } = {}) {
  return cn(BASE, VARIANTS[variant]);
}

function Badge({
  className,
  variant,
  ...props
}: HTMLAttributes<HTMLSpanElement> & { variant?: Variant }) {
  return <span className={cn(badgeVariants({ variant }), className)} {...props} />;
}

export { Badge };
