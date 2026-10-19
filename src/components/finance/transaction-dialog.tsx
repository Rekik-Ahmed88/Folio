import { useEffect, useMemo, useState, type FormEvent } from "react";
import { toast } from "sonner";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { categoriesFor } from "@/lib/finance/categories";
import { useFinanceStore } from "@/lib/finance/store";
import type { CategoryId, TxType } from "@/lib/finance/types";
import { useFinanceUi } from "@/lib/finance/ui";
import { cn } from "@/lib/utils";

type FormState = {
  type: TxType;
  amount: string;
  category: CategoryId;
  date: string;
  note: string;
  recurring: boolean;
  accountId: string;
};

function todayIso(): string {
  const d = new Date();
  const y = d.getFullYear();
  const m = String(d.getMonth() + 1).padStart(2, "0");
  const day = String(d.getDate()).padStart(2, "0");
  return `${y}-${m}-${day}`;
}

function emptyForm(): FormState {
  return {
    type: "expense",
    amount: "",
    category: "groceries",
    date: todayIso(),
    note: "",
    recurring: false,
    accountId: useFinanceUi.getState().selectedAccountId,
  };
}

export function TransactionDialog() {
  const editor = useFinanceUi((s) => s.editor);
  const closeEditor = useFinanceUi((s) => s.closeEditor);
  const addTransaction = useFinanceStore((s) => s.addTransaction);
  const updateTransaction = useFinanceStore((s) => s.updateTransaction);
  const accounts = useFinanceStore((s) => s.accounts);
  const [form, setForm] = useState<FormState>(emptyForm);

  const open = editor !== null;
  const editing = editor?.mode === "edit" ? editor.transaction : null;

  useEffect(() => {
    if (editor?.mode === "edit") {
      const t = editor.transaction;
      setForm({
        type: t.type,
        amount: String(t.amount),
        category: t.category,
        date: t.date,
        note: t.note,
        recurring: t.recurring ?? false,
        accountId: t.accountId ?? useFinanceUi.getState().selectedAccountId,
      });
    } else {
      setForm(emptyForm());
    }
  }, [editor]);

  const categoryOptions = useMemo(
    () => categoriesFor(form.type),
    [form.type],
  );

  function setType(type: TxType) {
    const options = categoriesFor(type);
    const stillValid = options.some((c) => c.id === form.category);
    setForm((f) => ({
      ...f,
      type,
      category: stillValid ? f.category : options[0].id,
    }));
  }

  function onSubmit(e: FormEvent) {
    e.preventDefault();
    const amount = Number.parseFloat(form.amount.replace(/,/g, ""));
    if (!Number.isFinite(amount) || amount <= 0) {
      toast.error("Enter an amount greater than zero.");
      return;
    }
    if (!form.date) {
      toast.error("Choose a date.");
      return;
    }
    const payload = {
      type: form.type,
      amount: Math.round(amount * 100) / 100,
      category: form.category,
      date: form.date,
      note: form.note.trim(),
      recurring: form.recurring,
      accountId: form.accountId,
    };
    if (editing) {
      updateTransaction(editing.id, payload);
      toast.success("Transaction updated");
    } else {
      addTransaction(payload);
      toast.success("Transaction added");
    }
    closeEditor();
  }

  return (
    <Dialog open={open} onOpenChange={(next) => !next && closeEditor()}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>
            {editing ? "Edit transaction" : "Add transaction"}
          </DialogTitle>
          <DialogDescription>
            {editing
              ? "Adjust the details of this entry."
              : "Log income or an expense. Amounts stay on this device."}
          </DialogDescription>
        </DialogHeader>
        <form onSubmit={onSubmit} className="grid gap-4">
          <div className="grid grid-cols-2 gap-1 rounded-lg bg-secondary p-1">
            {(["expense", "income"] as const).map((type) => (
              <button
                key={type}
                type="button"
                onClick={() => setType(type)}
                className={cn(
                  "h-10 rounded-md text-sm font-medium capitalize transition-colors duration-150",
                  form.type === type
                    ? "bg-card text-foreground shadow-[var(--shadow-border)]"
                    : "text-muted-foreground hover:text-foreground",
                )}
              >
                {type}
              </button>
            ))}
          </div>
          <div className="grid gap-2">
            <Label htmlFor="amount">Amount</Label>
            <div className="relative">
              <span className="pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-sm text-muted-foreground">
                $
              </span>
              <Input
                id="amount"
                inputMode="decimal"
                placeholder="0.00"
                value={form.amount}
                onChange={(e) =>
                  setForm((f) => ({ ...f, amount: e.target.value }))
                }
                className="pl-7 tabular"
                autoFocus
              />
            </div>
          </div>
          <div className="grid grid-cols-2 gap-3">
            <div className="grid gap-2">
              <Label>Category</Label>
              <Select
                value={form.category}
                onValueChange={(value) =>
                  setForm((f) => ({ ...f, category: value as CategoryId }))
                }
              >
                <SelectTrigger aria-label="Category">
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  {categoryOptions.map((c) => (
                    <SelectItem key={c.id} value={c.id}>
                      {c.label}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
            </div>
            <div className="grid gap-2">
              <Label htmlFor="date">Date</Label>
              <Input
                id="date"
                type="date"
                value={form.date}
                onChange={(e) =>
                  setForm((f) => ({ ...f, date: e.target.value }))
                }
              />
            </div>
          </div>
          <div className="grid gap-2">
            <Label htmlFor="note">Note</Label>
            <Input
              id="note"
              placeholder="Optional"
              value={form.note}
              onChange={(e) =>
                setForm((f) => ({ ...f, note: e.target.value }))
              }
            />
          </div>
          <div className="flex flex-col gap-1.5">
            <Label htmlFor="tx-account">Account</Label>
            <Select value={form.accountId} onValueChange={(v) => setForm((f) => ({ ...f, accountId: v }))}>
              <SelectTrigger id="tx-account">
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                {accounts.map((a) => (
                  <SelectItem key={a.id} value={a.id}>
                    {a.name}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          </div>
          <label className="flex items-center gap-2 text-sm">
            <input
              type="checkbox"
              checked={form.recurring}
              onChange={(e) => setForm((f) => ({ ...f, recurring: e.target.checked }))}
              className="size-4 rounded accent-primary"
            />
            Recurring monthly
          </label>
          <DialogFooter>
            <Button type="button" variant="outline" onClick={closeEditor}>
              Cancel
            </Button>
            <Button type="submit">{editing ? "Save" : "Add"}</Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
