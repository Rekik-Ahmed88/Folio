import { formatMoney, formatMonthShort } from "@/lib/finance/format";

/**
 * Shared recharts tooltip for the income/expense charts.
 * `tone` controls the In/Out line colors: "colored" (cash flow) or
 * "muted" (insights).
 */
export function ChartTooltip({
  active,
  payload,
  label,
  tone = "colored",
}: {
  active?: boolean;
  payload?: Array<{ value: number; dataKey: string }>;
  label?: string;
  tone?: "colored" | "muted";
}) {
  if (!active || !payload?.length || !label) return null;
  const income = payload.find((p) => p.dataKey === "income")?.value ?? 0;
  const expense = payload.find((p) => p.dataKey === "expense")?.value ?? 0;
  return (
    <div className="rounded-md bg-popover px-3 py-2 text-xs shadow-[var(--shadow-popover)]">
      <p className="mb-1 font-medium">{formatMonthShort(label)}</p>
      <p className={tone === "colored" ? "tabular text-income" : "tabular"}>
        In {formatMoney(income, { cents: false })}
      </p>
      <p
        className={
          tone === "colored"
            ? "tabular text-expense"
            : "tabular text-muted-foreground"
        }
      >
        Out {formatMoney(expense, { cents: false })}
      </p>
    </div>
  );
}
