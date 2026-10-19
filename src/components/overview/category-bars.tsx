import { categoryMeta } from "@/lib/finance/categories";
import { formatMoney, percent } from "@/lib/finance/format";
import type { CategorySpend } from "@/lib/finance/stats";
import { cn } from "@/lib/utils";

export function CategoryBars({
  items,
  emptyLabel,
}: {
  items: CategorySpend[];
  emptyLabel: string;
}) {
  const active = items.filter((i) => i.amount > 0);
  const max = active[0]?.amount ?? 0;

  if (active.length === 0) {
    return (
      <p className="py-8 text-center text-sm text-muted-foreground">{emptyLabel}</p>
    );
  }

  return (
    <ul className="flex flex-col gap-3">
      {active.slice(0, 7).map((item) => {
        const Icon = categoryMeta(item.id).icon;
        const width = percent(item.amount, max);
        return (
          <li key={item.id} className="grid gap-1.5">
            <div className="flex items-center justify-between gap-3 text-sm">
              <span className="flex min-w-0 items-center gap-2 text-muted-foreground">
                <Icon className="size-3.5 shrink-0" />
                <span className="truncate text-foreground">{item.label}</span>
              </span>
              <span className="tabular text-foreground">
                {formatMoney(item.amount)}
              </span>
            </div>
            <div className="h-1.5 overflow-hidden rounded-full bg-accent">
              <div
                className={cn(
                  "h-full rounded-full bg-primary/80 transition-[width] duration-300 ease-out",
                )}
                style={{ width: `${Math.max(width, 3)}%` }}
              />
            </div>
          </li>
        );
      })}
    </ul>
  );
}
