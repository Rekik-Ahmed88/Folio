import { Link } from "@tanstack/react-router";
import { ArrowUpRight, Target } from "lucide-react";
import { GoalDialog } from "@/components/overview/goal-dialog";
import { Progress } from "@/components/ui/progress";
import { CategoryBars } from "@/components/overview/category-bars";
import { CashflowChart } from "@/components/overview/cashflow-chart";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { formatMoney } from "@/lib/finance/format";
import {
  balanceThrough,
  computeMonthStats,
  monthlySeries,
  monthTransactions,
} from "@/lib/finance/stats";
import { useFinanceStore } from "@/lib/finance/store";
import { useFinanceUi } from "@/lib/finance/ui";
import { useAccountTransactions } from "@/lib/finance/use-transactions";
import { categoryMeta } from "@/lib/finance/categories";
import { cn } from "@/lib/utils";

export function OverviewPage() {
  const monthKey = useFinanceUi((s) => s.monthKey);
  const openCreate = useFinanceUi((s) => s.openCreate);
  const transactions = useAccountTransactions();
  const budgets = useFinanceStore((s) => s.budgets);
  const startingBalance = useFinanceStore((s) => s.startingBalance);
  const goals = useFinanceStore((s) => s.goals);
  const openCreateGoal = useFinanceUi((s) => s.openCreateGoal);
  const openEditGoal = useFinanceUi((s) => s.openEditGoal);

  const stats = computeMonthStats(transactions, budgets, monthKey);
  const series = monthlySeries(transactions, monthKey, 6);
  const balance = balanceThrough(transactions, startingBalance);
  const recent = monthTransactions(transactions, monthKey).slice(0, 6);

  const pace =
    stats.income === 0 && stats.expense === 0
      ? "Add a first entry to see this month take shape."
      : stats.net >= 0
        ? `You are keeping ${Math.round(stats.savingsRate)}% of income this month.`
        : "Spending is ahead of income this month.";

  return (
    <div className="flex flex-col gap-6">
      <h1 className="sr-only">Overview</h1>
      <section className="folio-enter relative overflow-hidden rounded-2xl bg-card px-5 py-6 shadow-[var(--shadow-border)] sm:px-8 sm:py-8">
        <div
          aria-hidden
          className="pointer-events-none absolute -top-24 -left-16 size-72 rounded-full bg-hero-wash blur-2xl"
        />
        <p className="text-sm text-muted-foreground">Balance</p>
        <p className="mt-2 font-serif text-4xl tracking-tight tabular sm:text-5xl">
          {formatMoney(balance, { cents: true })}
        </p>
        <p
          className={cn(
            "mt-3 font-serif text-xl tabular sm:text-2xl",
            stats.net >= 0 ? "text-income" : "text-expense",
          )}
        >
          {formatMoney(stats.net, { signed: true })} this month
        </p>
        <p className="mt-2 max-w-md text-sm text-muted-foreground">{pace}</p>
        <div className="mt-6 grid grid-cols-3 gap-3 border-t border-border pt-5">
          <Metric label="Income" value={stats.income} tone="income" />
          <Metric label="Spent" value={stats.expense} tone="expense" />
          <Metric
            label="Budget left"
            value={stats.budgetRemaining}
            tone={stats.budgetRemaining >= 0 ? "default" : "expense"}
          />
        </div>
      </section>

      <section className="folio-enter folio-enter-2 grid gap-4 lg:grid-cols-5">
        <Card className="min-w-0 lg:col-span-3">
          <CardHeader>
            <CardTitle>Cash flow</CardTitle>
            <p className="text-sm text-muted-foreground">Last six months</p>
          </CardHeader>
          <CardContent>
            <CashflowChart data={series} />
          </CardContent>
        </Card>
        <Card className="min-w-0 lg:col-span-2">
          <CardHeader>
            <CardTitle>Where it went</CardTitle>
            <p className="text-sm text-muted-foreground">Spending this month</p>
          </CardHeader>
          <CardContent>
            <CategoryBars
              items={stats.byExpenseCategory}
              emptyLabel="No expenses recorded this month."
            />
          </CardContent>
        </Card>
      </section>

      <section className="folio-enter folio-enter-3">
        <Card>
          <CardHeader className="flex-row items-center justify-between">
            <div>
              <CardTitle>Recent activity</CardTitle>
              <p className="text-sm text-muted-foreground">This month</p>
            </div>
            <Button variant="ghost" size="sm" asChild>
              <Link to="/activity">
                See all
                <ArrowUpRight />
              </Link>
            </Button>
          </CardHeader>
          <CardContent className="px-0 pb-2">
            {recent.length === 0 ? (
              <div className="flex flex-col items-center gap-3 px-5 py-10 text-center">
                <p className="text-sm text-muted-foreground">
                  Nothing posted this month yet.
                </p>
                <Button type="button" size="sm" onClick={openCreate}>
                  Add transaction
                </Button>
              </div>
            ) : (
              <ul>
                {recent.map((t) => {
                  const meta = categoryMeta(t.category);
                  const Icon = meta.icon;
                  return (
                    <li
                      key={t.id}
                      className="flex items-center gap-3 border-t border-border px-5 py-3 first:border-t-0"
                    >
                      <span className="flex size-9 items-center justify-center rounded-md bg-secondary text-muted-foreground">
                        <Icon className="size-4" />
                      </span>
                      <div className="min-w-0 flex-1">
                        <p className="truncate text-sm font-medium">
                          {t.note || meta.label}
                        </p>
                        <p className="text-xs text-muted-foreground">
                          {meta.label}
                        </p>
                      </div>
                      <p
                        className={cn(
                          "tabular text-sm font-medium",
                          t.type === "income" ? "text-income" : "text-foreground",
                        )}
                      >
                        {formatMoney(
                          t.type === "income" ? t.amount : -t.amount,
                          { signed: true },
                        )}
                      </p>
                    </li>
                  );
                })}
              </ul>
            )}
          </CardContent>
        </Card>
      </section>
      <section className="folio-enter folio-enter-4">
        <Card>
          <CardHeader>
            <CardTitle className="flex items-center gap-2">
              <Target className="size-4" />
              Savings Goals
              <Button
                type="button"
                size="sm"
                variant="ghost"
                className="ml-auto"
                onClick={openCreateGoal}
              >
                Add goal
              </Button>
            </CardTitle>
          </CardHeader>
          <CardContent className="flex flex-col gap-3">
            {goals.length === 0 ? (
              <p className="text-sm text-muted-foreground">
                No goals yet. Add one to start tracking.
              </p>
            ) : (
              goals.map((goal) => {
                const pct =
                  goal.targetAmount > 0
                    ? Math.min(100, (goal.currentAmount / goal.targetAmount) * 100)
                    : 0;
                return (
                  <button
                    key={goal.id}
                    type="button"
                    onClick={() => openEditGoal(goal)}
                    className="flex flex-col gap-1.5 rounded-md p-3 text-left transition-colors hover:bg-accent/60"
                  >
                    <div className="flex items-center justify-between">
                      <span className="text-sm font-medium">{goal.name}</span>
                      <span className="text-sm tabular-nums">
                        {formatMoney(goal.currentAmount)} / {formatMoney(goal.targetAmount)}
                      </span>
                    </div>
                    <Progress value={pct} />
                    {goal.deadline && (
                      <p className="text-xs text-muted-foreground">
                        Due {goal.deadline}
                      </p>
                    )}
                  </button>
                );
              })
            )}
          </CardContent>
        </Card>
      </section>
      <GoalDialog />
    </div>
  );
}

function Metric({
  label,
  value,
  tone,
}: {
  label: string;
  value: number;
  tone: "income" | "expense" | "default";
}) {
  return (
    <div className="min-w-0">
      <p className="text-xs text-muted-foreground">{label}</p>
      <p
        className={cn(
          "mt-1 truncate font-serif text-lg tabular tracking-tight sm:text-xl",
          tone === "income" && "text-income",
          tone === "expense" && "text-expense",
        )}
      >
        {formatMoney(value, { cents: false })}
      </p>
    </div>
  );
}
