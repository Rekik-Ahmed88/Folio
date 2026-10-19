import { useId } from "react";
import {
  Area,
  AreaChart,
  CartesianGrid,
  ResponsiveContainer,
  Tooltip,
  XAxis,
  YAxis,
} from "recharts";
import { formatMonthShort } from "@/lib/finance/format";
import type { MonthPoint } from "@/lib/finance/stats";
import { ChartTooltip } from "@/components/charts/chart-tooltip";

export function CashflowChart({ data }: { data: MonthPoint[] }) {
  const gid = useId().replace(/:/g, "");
  const incomeId = `in-${gid}`;
  const expenseId = `out-${gid}`;

  return (
    <div className="h-56 w-full min-w-0 sm:h-64">
      <ResponsiveContainer width="100%" height="100%">
        <AreaChart data={data} margin={{ top: 8, right: 8, left: 0, bottom: 0 }}>
          <defs>
            <linearGradient id={incomeId} x1="0" y1="0" x2="0" y2="1">
              <stop offset="0%" stopColor="var(--color-income)" stopOpacity={0.28} />
              <stop offset="100%" stopColor="var(--color-income)" stopOpacity={0} />
            </linearGradient>
            <linearGradient id={expenseId} x1="0" y1="0" x2="0" y2="1">
              <stop offset="0%" stopColor="var(--color-chart)" stopOpacity={0.18} />
              <stop offset="100%" stopColor="var(--color-chart)" stopOpacity={0} />
            </linearGradient>
          </defs>
          <CartesianGrid
            vertical={false}
            stroke="var(--color-border)"
            strokeDasharray="0"
          />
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
          <Tooltip content={<ChartTooltip />} cursor={{ stroke: "var(--color-border)" }} />
          <Area
            type="monotone"
            dataKey="expense"
            stroke="var(--color-chart-muted)"
            fill={`url(#${expenseId})`}
            strokeWidth={1.5}
          />
          <Area
            type="monotone"
            dataKey="income"
            stroke="var(--color-income)"
            fill={`url(#${incomeId})`}
            strokeWidth={1.75}
          />
        </AreaChart>
      </ResponsiveContainer>
    </div>
  );
}
