import { MoreHorizontal, Pencil, Plus, Repeat, Search, Trash2, FileUp } from "lucide-react";
import { useMemo, useState } from "react";
import { toast } from "sonner";
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@/components/ui/alert-dialog";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { Input } from "@/components/ui/input";
import { categoryMeta } from "@/lib/finance/categories";
import { parseCsv } from "@/lib/finance/csv";
import { pickCsvFile } from "@/lib/finance/file-io";
import { formatDayLong, formatMoney } from "@/lib/finance/format";
import { monthTransactions } from "@/lib/finance/stats";
import { useFinanceStore } from "@/lib/finance/store";
import type { Transaction, TxType } from "@/lib/finance/types";
import { useFinanceUi } from "@/lib/finance/ui";
import { useAccountTransactions } from "@/lib/finance/use-transactions";
import { cn } from "@/lib/utils";

const FILTERS: { id: "all" | TxType; label: string }[] = [
  { id: "all", label: "All" },
  { id: "expense", label: "Expenses" },
  { id: "income", label: "Income" },
];

export function ActivityPage() {
  const monthKey = useFinanceUi((s) => s.monthKey);
  const openCreate = useFinanceUi((s) => s.openCreate);
  const openEdit = useFinanceUi((s) => s.openEdit);
  const transactions = useAccountTransactions();
  const deleteTransaction = useFinanceStore((s) => s.deleteTransaction);
  const importTransactions = useFinanceStore((s) => s.importTransactions);
  const [query, setQuery] = useState("");
  const [filter, setFilter] = useState<"all" | TxType>("all");
  const [pendingDelete, setPendingDelete] = useState<Transaction | null>(null);
  const [csvPreview, setCsvPreview] = useState<Transaction[] | null>(null);

  const handleCsvImport = async () => {
    try {
      const text = await pickCsvFile();
      if (text === null) return;
      const txs = parseCsv(text);
      if (txs.length > 0) setCsvPreview(txs);
      else toast.error("No valid transactions found in CSV");
    } catch {
      toast.error("Failed to read CSV file");
    }
  };

  const monthTx = monthTransactions(transactions, monthKey);

  const visible = useMemo(() => {
    const q = query.trim().toLowerCase();
    return monthTx.filter((t) => {
      if (filter !== "all" && t.type !== filter) return false;
      if (!q) return true;
      const meta = categoryMeta(t.category);
      return (
        t.note.toLowerCase().includes(q) ||
        meta.label.toLowerCase().includes(q)
      );
    });
  }, [monthTx, filter, query]);

  const groups = useMemo(() => {
    const map = new Map<string, Transaction[]>();
    for (const t of visible) {
      const list = map.get(t.date) ?? [];
      list.push(t);
      map.set(t.date, list);
    }
    return [...map.entries()];
  }, [visible]);

  return (
    <div className="flex flex-col gap-5">
      <h1 className="font-serif text-2xl tracking-tight">Activity</h1>
      <div className="folio-enter flex flex-col gap-3 sm:flex-row sm:items-center">
        <div className="relative min-w-0 flex-1">
          <Search className="pointer-events-none absolute top-1/2 left-3 size-4 -translate-y-1/2 text-muted-foreground" />
          <Input
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Search notes or categories"
            className="pl-9"
            aria-label="Search transactions"
          />
        </div>
        <div className="flex gap-1 rounded-lg bg-secondary p-1">
          {FILTERS.map((f) => (
            <button
              key={f.id}
              type="button"
              onClick={() => setFilter(f.id)}
              className={cn(
                "h-9 rounded-md px-3 text-sm font-medium transition-colors duration-150",
                filter === f.id
                  ? "bg-card text-foreground shadow-[var(--shadow-border)]"
                  : "text-muted-foreground hover:text-foreground",
              )}
            >
              {f.label}
            </button>
          ))}
        </div>
        <Button
          type="button"
          size="sm"
          variant="outline"
          onClick={() => void handleCsvImport()}
        >
          <FileUp className="size-4" />
          Import CSV
        </Button>
      </div>

      {groups.length === 0 ? (
        <div className="flex flex-col items-center gap-3 rounded-xl bg-card px-5 py-16 text-center shadow-[var(--shadow-border)]">
          <p className="font-serif text-xl">No activity this month</p>
          <p className="max-w-sm text-sm text-muted-foreground">
            {query || filter !== "all"
              ? "Nothing matches those filters."
              : "Start the month by logging a payment or a bit of income."}
          </p>
          <Button type="button" onClick={openCreate}>
            <Plus />
            Add transaction
          </Button>
        </div>
      ) : (
        <div className="folio-enter folio-enter-2 flex flex-col gap-6">
          {groups.map(([date, items]) => {
            const dayNet = items.reduce(
              (s, t) => s + (t.type === "income" ? t.amount : -t.amount),
              0,
            );
            return (
              <section key={date} className="flex flex-col gap-2">
                <div className="flex items-baseline justify-between px-1">
                  <h2 className="text-sm font-medium text-muted-foreground">
                    {formatDayLong(date)}
                  </h2>
                  <p
                    className={cn(
                      "tabular text-xs",
                      dayNet >= 0 ? "text-income" : "text-muted-foreground",
                    )}
                  >
                    {formatMoney(dayNet, { signed: true })}
                  </p>
                </div>
                <ul className="overflow-hidden rounded-xl bg-card shadow-[var(--shadow-border)]">
                  {items.map((t, index) => {
                    const meta = categoryMeta(t.category);
                    const Icon = meta.icon;
                    return (
                      <li
                        key={t.id}
                        className={cn(
                          "flex items-center gap-3 px-4 py-3",
                          index > 0 && "border-t border-border",
                        )}
                      >
                        <span className="flex size-10 items-center justify-center rounded-md bg-secondary text-muted-foreground">
                          <Icon className="size-4" />
                        </span>
                        <div className="min-w-0 flex-1">
                          <p className="truncate text-sm font-medium">
                            {t.note || meta.label}
                          </p>
                          {t.recurring && <Repeat className="size-3 text-muted-foreground" />}
                          <div className="mt-0.5 flex items-center gap-2">
                            <Badge
                              variant={t.type === "income" ? "income" : "outline"}
                            >
                              {meta.label}
                            </Badge>
                          </div>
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
                        <DropdownMenu>
                          <DropdownMenuTrigger asChild>
                            <Button
                              variant="ghost"
                              size="icon-sm"
                              aria-label="Transaction actions"
                            >
                              <MoreHorizontal />
                            </Button>
                          </DropdownMenuTrigger>
                          <DropdownMenuContent align="end">
                            <DropdownMenuItem onSelect={() => openEdit(t)}>
                              <Pencil className="size-4" />
                              Edit
                            </DropdownMenuItem>
                            <DropdownMenuItem
                              variant="destructive"
                              onSelect={() => setPendingDelete(t)}
                            >
                              <Trash2 className="size-4" />
                              Delete
                            </DropdownMenuItem>
                          </DropdownMenuContent>
                        </DropdownMenu>
                      </li>
                    );
                  })}
                </ul>
              </section>
            );
          })}
        </div>
      )}

      <AlertDialog
        open={pendingDelete !== null}
        onOpenChange={(open) => !open && setPendingDelete(null)}
      >
        <AlertDialogContent>
          <AlertDialogHeader>
            <AlertDialogTitle>Delete this transaction?</AlertDialogTitle>
            <AlertDialogDescription>
              {pendingDelete
                ? `${pendingDelete.note || categoryMeta(pendingDelete.category).label} · ${formatMoney(pendingDelete.amount)} will be removed.`
                : ""}
            </AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogCancel>Cancel</AlertDialogCancel>
            <AlertDialogAction
              onClick={() => {
                if (!pendingDelete) return;
                deleteTransaction(pendingDelete.id);
                setPendingDelete(null);
                toast.success("Transaction deleted");
              }}
            >
              Delete
            </AlertDialogAction>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>
      <Dialog open={csvPreview !== null} onOpenChange={(next) => !next && setCsvPreview(null)}>
        <DialogContent className="sm:max-w-lg">
          <DialogHeader>
            <DialogTitle>Import {csvPreview?.length ?? 0} transactions</DialogTitle>
            <DialogDescription>Preview of the first 5 rows:</DialogDescription>
          </DialogHeader>
          <ul className="flex flex-col gap-1 text-sm">
            {csvPreview?.slice(0, 5).map((t) => (
              <li key={t.id} className="flex justify-between">
                <span>{t.date} — {t.note || t.category}</span>
                <span className="tabular-nums">
                  {t.type === "expense" ? "-" : "+"}
                  {formatMoney(t.amount)}
                </span>
              </li>
            ))}
          </ul>
          <DialogFooter>
            <Button type="button" variant="ghost" onClick={() => setCsvPreview(null)}>
              Cancel
            </Button>
            <Button
              type="button"
              onClick={() => {
                if (csvPreview) {
                  importTransactions(csvPreview);
                  toast.success(`Imported ${csvPreview.length} transactions`);
                }
                setCsvPreview(null);
              }}
            >
              Import
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </div>
  );
}
