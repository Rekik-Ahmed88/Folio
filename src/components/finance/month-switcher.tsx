import { ChevronLeft, ChevronRight } from "lucide-react";
import { Button } from "@/components/ui/button";
import { formatMonthTitle, shiftMonth } from "@/lib/finance/format";
import { useFinanceUi } from "@/lib/finance/ui";

export function MonthSwitcher() {
  const monthKey = useFinanceUi((s) => s.monthKey);
  const setMonthKey = useFinanceUi((s) => s.setMonthKey);

  return (
    <div className="flex items-center gap-1">
      <Button
        type="button"
        variant="ghost"
        size="icon-sm"
        aria-label="Previous month"
        onClick={() => setMonthKey(shiftMonth(monthKey, -1))}
      >
        <ChevronLeft />
      </Button>
      <p
        key={monthKey}
        className="folio-month min-w-40 text-center font-serif text-lg font-medium tracking-tight"
      >
        {formatMonthTitle(monthKey)}
      </p>
      <Button
        type="button"
        variant="ghost"
        size="icon-sm"
        aria-label="Next month"
        onClick={() => setMonthKey(shiftMonth(monthKey, 1))}
      >
        <ChevronRight />
      </Button>
    </div>
  );
}
