import { Check } from "lucide-react";
import { useState, type FormEvent } from "react";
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
import { useFinanceStore } from "@/lib/finance/store";
import type { Account, AccountType } from "@/lib/finance/types";
import { useFinanceUi } from "@/lib/finance/ui";
import { cn } from "@/lib/utils";

const ACCOUNT_TYPES: { value: AccountType; label: string }[] = [
  { value: "checking", label: "Checking" },
  { value: "savings", label: "Savings" },
  { value: "credit", label: "Credit" },
  { value: "cash", label: "Cash" },
];

export function AccountDialog({
  open,
  onOpenChange,
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
}) {
  const accounts = useFinanceStore((s) => s.accounts);
  const addAccount = useFinanceStore((s) => s.addAccount);
  const updateAccount = useFinanceStore((s) => s.updateAccount);
  const deleteAccount = useFinanceStore((s) => s.deleteAccount);
  const selectedAccountId = useFinanceUi((s) => s.selectedAccountId);
  const setSelectedAccountId = useFinanceUi((s) => s.setSelectedAccountId);
  const [editing, setEditing] = useState<Account | null>(null);
  const [name, setName] = useState("");
  const [type, setType] = useState<AccountType>("checking");

  function reset() {
    setEditing(null);
    setName("");
    setType("checking");
  }

  function startEdit(account: Account) {
    setEditing(account);
    setName(account.name);
    setType(account.type);
  }

  function handleDelete(id: string) {
    deleteAccount(id);
    // Never leave the selected account pointing at something that is gone.
    if (selectedAccountId === id) {
      const fallback = accounts.find((a) => a.id !== id);
      setSelectedAccountId(fallback?.id ?? "acc-main");
    }
    if (editing?.id === id) reset();
    toast.success("Account deleted");
  }

  function onSubmit(e: FormEvent) {
    e.preventDefault();
    if (!name.trim()) {
      toast.error("Enter an account name");
      return;
    }
    if (editing) {
      updateAccount(editing.id, { name: name.trim(), type });
      toast.success("Account updated");
    } else {
      addAccount({ name: name.trim(), type });
      toast.success("Account created");
    }
    reset();
  }

  return (
    <Dialog
      open={open}
      onOpenChange={(next) => {
        onOpenChange(next);
        if (!next) reset();
      }}
    >
      <DialogContent className="sm:max-w-md">
        <DialogHeader>
          <DialogTitle>{editing ? "Edit account" : "Add account"}</DialogTitle>
          <DialogDescription>
            {editing ? `Edit "${editing.name}"` : "Add a new account to track."}
          </DialogDescription>
        </DialogHeader>
        <form onSubmit={onSubmit} className="flex flex-col gap-4">
          <div className="flex flex-col gap-1.5">
            <Label htmlFor="acc-name">Name</Label>
            <Input
              id="acc-name"
              value={name}
              onChange={(e) => setName(e.target.value)}
              placeholder="Main"
            />
          </div>
          <div className="flex flex-col gap-1.5">
            <Label htmlFor="acc-type">Type</Label>
            <Select value={type} onValueChange={(v) => setType(v as AccountType)}>
              <SelectTrigger id="acc-type">
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                {ACCOUNT_TYPES.map((t) => (
                  <SelectItem key={t.value} value={t.value}>
                    {t.label}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          </div>
          <DialogFooter className="flex-row gap-2">
            {editing && (
              <Button
                type="button"
                variant="ghost"
                className="text-destructive"
                onClick={() => handleDelete(editing.id)}
              >
                Delete
              </Button>
            )}
            <Button
              type="button"
              variant="ghost"
              onClick={() => {
                onOpenChange(false);
                reset();
              }}
            >
              Cancel
            </Button>
            <Button type="submit">{editing ? "Save" : "Create"}</Button>
          </DialogFooter>
        </form>
        <div className="mt-2 flex flex-col gap-1">
          {accounts.map((a) => {
            const active = a.id === selectedAccountId;
            return (
              <div
                key={a.id}
                className="flex items-center justify-between rounded-md p-2 text-sm"
              >
                <button
                  type="button"
                  aria-current={active}
                  onClick={() => setSelectedAccountId(a.id)}
                  className="flex items-center gap-2 rounded-sm px-1 py-0.5 transition-colors hover:text-foreground"
                >
                  <Check
                    className={cn(
                      "size-3.5 shrink-0",
                      active ? "text-income" : "text-transparent",
                    )}
                  />
                  <span>
                    {a.name} ({a.type})
                  </span>
                </button>
                <div className="flex gap-1">
                  <Button
                    type="button"
                    size="sm"
                    variant="ghost"
                    onClick={() => startEdit(a)}
                  >
                    Edit
                  </Button>
                  <Button
                    type="button"
                    size="sm"
                    variant="ghost"
                    className="text-destructive"
                    onClick={() => handleDelete(a.id)}
                  >
                    Delete
                  </Button>
                </div>
              </div>
            );
          })}
        </div>
      </DialogContent>
    </Dialog>
  );
}
