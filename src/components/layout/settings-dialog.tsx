import {
  ArrowLeftRight,
  Download,
  Compass,
  Moon,
  RotateCcw,
  Sun,
  Trash2,
  Upload,
  Wallet,
} from "lucide-react";
import { useState } from "react";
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
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { importLedger, saveLedger } from "@/lib/finance/file-io";
import { loadData } from "@/lib/api";
import { useFinanceStore } from "@/lib/finance/store";
import { AccountDialog } from "@/components/layout/account-dialog";
import { SyncDialog } from "@/components/sync/sync-dialog";
import { useFinanceUi } from "@/lib/finance/ui";

export function SettingsDialog({
  open,
  onOpenChange,
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
}) {
  const theme = useFinanceUi((s) => s.theme);
  const setTheme = useFinanceUi((s) => s.setTheme);
  const restoreDemo = useFinanceStore((s) => s.restoreDemo);
  const clearAll = useFinanceStore((s) => s.clearAll);
  const [restoreOpen, setRestoreOpen] = useState(false);
  const [clearOpen, setClearOpen] = useState(false);
  const [syncOpen, setSyncOpen] = useState(false);
  const [accountOpen, setAccountOpen] = useState(false);

  const handleExport = async () => {
    try {
      const filename = `folio-export-${new Date().toISOString().slice(0, 10)}.json`;
      if (await saveLedger(filename)) {
        toast.success("Data exported");
      }
    } catch {
      toast.error("Export failed");
    }
  };

  const handleImport = async () => {
    try {
      if (await importLedger()) {
        const data = await loadData();
        useFinanceStore.getState().hydrateData(data);
        toast.success("Data imported");
      }
    } catch {
      toast.error("Import failed");
    }
  };

  return (
    <>
      <Dialog open={open} onOpenChange={onOpenChange}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>Settings</DialogTitle>
          </DialogHeader>
          <div className="flex flex-col gap-1">
            <Button
              type="button"
              variant="ghost"
              className="justify-start"
              onClick={() => {
                onOpenChange(false);
                window.dispatchEvent(new Event("folio:start-tour"));
              }}
            >
              <Compass className="size-4" />
              Take the tour
            </Button>
            <Button
              type="button"
              variant="ghost"
              className="justify-start"
              onClick={() => setTheme(theme === "dark" ? "light" : "dark")}
            >
              {theme === "dark" ? (
                <Sun className="size-4" />
              ) : (
                <Moon className="size-4" />
              )}
              {theme === "dark" ? "Light mode" : "Dark mode"}
            </Button>
            <Button
              type="button"
              variant="ghost"
              className="justify-start"
              onClick={() => void handleExport()}
            >
              <Download className="size-4" />
              Export data
            </Button>
            <Button
              type="button"
              variant="ghost"
              className="justify-start"
              onClick={() => void handleImport()}
            >
              <Upload className="size-4" />
              Import data
            </Button>
            <Button
              type="button"
              variant="ghost"
              className="justify-start"
              onClick={() => setSyncOpen(true)}
            >
              <ArrowLeftRight className="size-4" />
              Sync
            </Button>
            <Button
              type="button"
              variant="ghost"
              className="justify-start"
              onClick={() => setAccountOpen(true)}
            >
              <Wallet className="size-4" />
              Switch account
            </Button>
            <Button
              type="button"
              variant="ghost"
              className="justify-start"
              onClick={() => setRestoreOpen(true)}
            >
              <RotateCcw className="size-4" />
              Restore demo
            </Button>
            <Button
              type="button"
              variant="ghost"
              className="justify-start text-destructive"
              onClick={() => setClearOpen(true)}
            >
              <Trash2 className="size-4" />
              Clear all data
            </Button>
          </div>
          <p className="text-xs text-muted-foreground">
            Stays on this device. Nothing is uploaded.
          </p>
        </DialogContent>
      </Dialog>

      <AlertDialog open={restoreOpen} onOpenChange={setRestoreOpen}>
        <AlertDialogContent>
          <AlertDialogHeader>
            <AlertDialogTitle>Restore demo ledger?</AlertDialogTitle>
            <AlertDialogDescription>
              Your current transactions will be replaced with the sample
              data. Budgets and goals are kept.
            </AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogCancel>Cancel</AlertDialogCancel>
            <AlertDialogAction
              onClick={() => {
                restoreDemo();
                toast.success("Demo ledger restored");
                setRestoreOpen(false);
              }}
            >
              Restore
            </AlertDialogAction>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>

      <AlertDialog open={clearOpen} onOpenChange={setClearOpen}>
        <AlertDialogContent>
          <AlertDialogHeader>
            <AlertDialogTitle>Clear this ledger?</AlertDialogTitle>
            <AlertDialogDescription>
              Every transaction on this device will be removed. Budgets stay,
              amounts reset to the defaults.
            </AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogCancel>Keep data</AlertDialogCancel>
            <AlertDialogAction
              onClick={() => {
                clearAll();
                toast.success("Ledger cleared");
                setClearOpen(false);
              }}
            >
              Clear
            </AlertDialogAction>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>
      <SyncDialog open={syncOpen} onOpenChange={setSyncOpen} />
      <AccountDialog open={accountOpen} onOpenChange={setAccountOpen} />
    </>
  );
}
