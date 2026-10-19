import {
  Bar,
  BarChart,
  CartesianGrid,
  ResponsiveContainer,
  Tooltip,
  XAxis,
  YAxis,
} from "recharts";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { formatMoney, formatMonthShort } from "@/lib/finance/format";
import { monthlySeries, previousMonthDelta } from "@/lib/finance/stats";
import { useFinanceStore } from "@/lib/finance/store";
import { useFinanceUi } from "@/lib/finance/ui";
import { useAccountTransactions } from "@/lib/finance/use-transactions";
import { cn } from "@/lib/utils";
import { ChartTooltip } from "@/components/charts/chart-tooltip";

export function InsightsPage() {
  const monthKey = useFinanceUi((s) => s.monthKey);
  const transactions = useAccountTransactions();
  const budgets = useFinanceStore((s) => s.budgets);
  const delta = previousMonthDelta(transactions, budgets, monthKey);
  const stats = delta.current;
  const series = monthlySeries(transactions, monthKey, 6);
  const top = stats.byExpenseCategory.find((c) => c.amount > 0);
  const topIncome = stats.byIncomeCategory[0];

  const projectedOver =
    stats.projectedExpense > stats.budgetTotal && stats.budgetTotal > 0;

  return (
    <div className="flex flex-col gap-6">
      <h1 className="font-serif text-2xl tracking-tight">Insights</h1>
      <section className="folio-enter grid gap-3 sm:grid-cols-3">
        <StatCard
          label="Savings rate"
          value={
            stats.income === 0
              ? "—"
              : `${Math.round(stats.savingsRate)}%`
          }
          hint={
            stats.income === 0
              ? "Needs income this month"
              : stats.savingsRate >= 20
                ? "Above a healthy 20% line"
                : "Under the 20% rule of thumb"
          }
        />
        <StatCard
          label="Daily spend"
          value={formatMoney(stats.dailySpend, { cents: false })}
          hint={`${stats.daysElapsed} of ${stats.daysInMonth} days elapsed`}
        />
        <StatCard
          label="Projected spend"
          value={formatMoney(stats.projectedExpense, { cents: false })}
          hint={
            projectedOver
              ? "On pace to exceed the envelope"
              : "On pace to stay inside budget"
          }
          tone={projectedOver ? "expense" : "default"}
        />
      </section>

      <section className="folio-enter folio-enter-2 grid gap-3 sm:grid-cols-2">
        <DeltaCard
          label="Income vs last month"
          value={delta.incomeDelta}
          invert={false}
        />
        <DeltaCard
          label="Spending vs last month"
          value={delta.expenseDelta}
          invert
        />
      </section>

      <Card className="folio-enter folio-enter-3 min-w-0">
        <CardHeader>
          <CardTitle>Income and spend</CardTitle>
          <p className="text-sm text-muted-foreground">Six-month comparison</p>
        </CardHeader>
        <CardContent>
          <div className="h-56 w-full min-w-0 sm:h-64">
            <ResponsiveContainer width="100%" height="100%">
              <BarChart data={series} barGap={4} barCategoryGap="28%">
                <CartesianGrid vertical={false} stroke="var(--color-border)" />
                <XAxis
                  dataKey="key"
                  tickFormatter={formatMonthShort}
                  tick={{ fill: "var(--color-muted-foreground)", fontSize: 12 }}
                  axisLine={false}
                  tickLine={false}
                />
                <YAxis
                  tickFormatter={(v: number) =>
                    v >= 1000 ? `${Math.round(v / 1000)}k` : String(v)
                  }
                  tick={{ fill: "var(--color-muted-foreground)", fontSize: 12 }}
                  axisLine={false}
                  tickLine={false}
                  width={36}
                />
                <Tooltip
                  content={<ChartTooltip tone="muted" />}
                  cursor={{ fill: "var(--color-accent)" }}
                />
                <Bar
                  dataKey="income"
                  fill="var(--color-primary)"
                  radius={[4, 4, 0, 0]}
                  maxBarSize={18}
                />
                <Bar
                  dataKey="expense"
                  fill="var(--color-chart-muted)"
                  radius={[4, 4, 0, 0]}
                  maxBarSize={18}
                />
              </BarChart>
            </ResponsiveContainer>
          </div>
        </CardContent>
      </Card>

      <section className="folio-enter folio-enter-4 grid gap-3 sm:grid-cols-2">
        <Card>
          <CardHeader>
            <CardTitle>Largest expense</CardTitle>
          </CardHeader>
          <CardContent>
            {top ? (
              <>
                <p className="font-serif text-2xl tracking-tight">{top.label}</p>
                <p className="mt-1 tabular text-muted-foreground">
                  {formatMoney(top.amount)} · {Math.round(top.share)}% of spend
                </p>
              </>
            ) : (
              <p className="text-sm text-muted-foreground">No expenses yet.</p>
            )}
          </CardContent>
        </Card>
        <Card>
          <CardHeader>
            <CardTitle>Largest income</CardTitle>
          </CardHeader>
          <CardContent>
            {topIncome ? (
              <>
                <p className="font-serif text-2xl tracking-tight">
                  {topIncome.label}
                </p>
                <p className="mt-1 tabular text-muted-foreground">
                  {formatMoney(topIncome.amount)} · {Math.round(topIncome.share)}% of
                  income
                </p>
              </>
            ) : (
              <p className="text-sm text-muted-foreground">No income yet.</p>
            )}
          </CardContent>
        </Card>
      </section>
    </div>
  );
}

function StatCard({
  label,
  value,
  hint,
  tone = "default",
}: {
  label: string;
  value: string;
  hint: string;
  tone?: "default" | "expense";
}) {
  return (
    <Card>
      <CardContent className="pt-5">
        <p className="text-xs text-muted-foreground">{label}</p>
        <p
          className={cn(
            "mt-2 font-serif text-3xl tracking-tight tabular",
            tone === "expense" && "text-expense",
          )}
        >
          {value}
        </p>
        <p className="mt-2 text-xs text-muted-foreground">{hint}</p>
      </CardContent>
    </Card>
  );
}

function DeltaCard({
  label,
  value,
  invert,
}: {
  label: string;
  value: number;
  invert: boolean;
}) {
  const good = invert ? value <= 0 : value >= 0;
  return (
    <Card>
      <CardContent className="pt-5">
        <p className="text-xs text-muted-foreground">{label}</p>
        <p
          className={cn(
            "mt-2 font-serif text-2xl tracking-tight tabular",
            value === 0
              ? "text-foreground"
              : good
                ? "text-income"
                : "text-expense",
          )}
        >
          {formatMoney(value, { signed: true })}
        </p>
      </CardContent>
    </Card>
  );
}
