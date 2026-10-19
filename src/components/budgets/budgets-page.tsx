import { useState } from "react";
import { toast } from "sonner";
import { Button } from "@/components/ui/button";
import { Card, CardContent } from "@/components/ui/card";
import { Input } from "@/components/ui/input";
import { Progress } from "@/components/ui/progress";
import { EXPENSE_CATEGORIES, categoryMeta } from "@/lib/finance/categories";
import { formatMoney, percent } from "@/lib/finance/format";
import { computeMonthStats } from "@/lib/finance/stats";
import { useFinanceStore } from "@/lib/finance/store";
import { useFinanceUi } from "@/lib/finance/ui";
import { useAccountTransactions } from "@/lib/finance/use-transactions";
import { cn } from "@/lib/utils";

export function BudgetsPage() {
  const monthKey = useFinanceUi((s) => s.monthKey);
  const transactions = useAccountTransactions();
  const budgets = useFinanceStore((s) => s.budgets);
  const setBudget = useFinanceStore((s) => s.setBudget);
  const stats = computeMonthStats(transactions, budgets, monthKey);
  const [editing, setEditing] = useState<string | null>(null);
  const [draft, setDraft] = useState("");

  const used = percent(stats.budgetSpent, stats.budgetTotal);

  return (
    <div className="flex flex-col gap-6">
      <h1 className="font-serif text-2xl tracking-tight">Budgets</h1>
      <Card className="folio-enter">
        <CardContent className="pt-5">
          <p className="text-sm text-muted-foreground">Monthly envelope</p>
          <p className="mt-2 font-serif text-3xl tracking-tight tabular">
            {formatMoney(stats.budgetSpent)}
            <span className="text-muted-foreground">
              {" "}
              of {formatMoney(stats.budgetTotal, { cents: false })}
            </span>
          </p>
          <Progress
            value={Math.min(used, 100)}
            className="mt-4"
            indicatorClassName={used > 100 ? "bg-expense" : undefined}
          />
          <p className="mt-3 text-sm text-muted-foreground">
            {stats.budgetRemaining >= 0
              ? `${formatMoney(stats.budgetRemaining)} left across categories.`
              : `${formatMoney(Math.abs(stats.budgetRemaining))} over the planned envelope.`}
          </p>
        </CardContent>
      </Card>

      <ul className="folio-enter folio-enter-2 flex flex-col gap-2">
        {EXPENSE_CATEGORIES.map((cat) => {
          const row = stats.byExpenseCategory.find((c) => c.id === cat.id);
          const spent = row?.amount ?? 0;
          const planned = row?.budget ?? 0;
          const pct = planned > 0 ? percent(spent, planned) : spent > 0 ? 100 : 0;
          const over = planned > 0 && spent > planned;
          const Icon = categoryMeta(cat.id).icon;
          const isEditing = editing === cat.id;

          return (
            <li key={cat.id}>
              <div className="rounded-xl bg-card px-4 py-4 shadow-[var(--shadow-border)]">
                <div className="flex items-start gap-3">
                  <span className="mt-0.5 flex size-10 items-center justify-center rounded-md bg-secondary text-muted-foreground">
                    <Icon className="size-4" />
                  </span>
                  <div className="min-w-0 flex-1">
                    <div className="flex items-baseline justify-between gap-3">
                      <p className="font-medium">{cat.label}</p>
                      <p className="tabular text-sm">
                        {formatMoney(spent)}
                        <span className="text-muted-foreground">
                          {" "}
                          / {formatMoney(planned, { cents: false })}
                        </span>
                      </p>
                    </div>
                    <Progress
                      value={Math.min(pct, 100)}
                      className="mt-3"
                      indicatorClassName={over ? "bg-expense" : undefined}
                    />
                    <div className="mt-2 flex items-center justify-between gap-2">
                      <p
                        className={cn(
                          "text-xs",
                          over ? "text-expense" : "text-muted-foreground",
                        )}
                      >
                        {planned === 0
                          ? "No budget set"
                          : over
                            ? `${formatMoney(spent - planned)} over`
                            : `${formatMoney(planned - spent)} remaining`}
                      </p>
                      {isEditing ? (
                        <form
                          className="flex items-center gap-2"
                          onSubmit={(e) => {
                            e.preventDefault();
                            const amount = Number.parseFloat(draft.replace(/,/g, ""));
                            if (!Number.isFinite(amount) || amount < 0) {
                              toast.error("Enter a valid budget.");
                              return;
                            }
                            setBudget(cat.id, Math.round(amount * 100) / 100);
                            setEditing(null);
                            toast.success(`${cat.label} budget saved`);
                          }}
                        >
                          <Input
                            value={draft}
                            onChange={(e) => setDraft(e.target.value)}
                            className="h-9 w-24"
                            inputMode="decimal"
                            aria-label={`${cat.label} budget`}
                            autoFocus
                          />
                          <Button type="submit" size="sm">
                            Save
                          </Button>
                          <Button
                            type="button"
                            size="sm"
                            variant="ghost"
                            onClick={() => setEditing(null)}
                          >
                            Cancel
                          </Button>
                        </form>
                      ) : (
                        <Button
                          type="button"
                          size="sm"
                          variant="ghost"
                          onClick={() => {
                            setEditing(cat.id);
                            setDraft(String(planned));
                          }}
                        >
                          Edit
                        </Button>
                      )}
                    </div>
                  </div>
                </div>
              </div>
            </li>
          );
        })}
      </ul>
    </div>
  );
}
