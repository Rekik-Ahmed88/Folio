import { useEffect, useState, type FormEvent } from "react";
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
import { useFinanceStore } from "@/lib/finance/store";
import { useFinanceUi } from "@/lib/finance/ui";

export function GoalDialog() {
  const goalEditor = useFinanceUi((s) => s.goalEditor);
  const closeGoalEditor = useFinanceUi((s) => s.closeGoalEditor);
  const addGoal = useFinanceStore((s) => s.addGoal);
  const updateGoal = useFinanceStore((s) => s.updateGoal);
  const deleteGoal = useFinanceStore((s) => s.deleteGoal);
  const [name, setName] = useState("");
  const [target, setTarget] = useState("");
  const [current, setCurrent] = useState("");
  const [deadline, setDeadline] = useState("");

  const open = goalEditor !== null;
  const editing = goalEditor?.mode === "edit" ? goalEditor.goal : null;

  useEffect(() => {
    if (editing) {
      setName(editing.name);
      setTarget(String(editing.targetAmount));
      setCurrent(String(editing.currentAmount));
      setDeadline(editing.deadline ?? "");
    } else {
      setName("");
      setTarget("");
      setCurrent("");
      setDeadline("");
    }
  }, [goalEditor]);

  function onSubmit(e: FormEvent) {
    e.preventDefault();
    const targetNum = parseFloat(target);
    const currentNum = parseFloat(current);
    if (!name.trim() || isNaN(targetNum) || targetNum <= 0) {
      toast.error("Enter a valid goal name and target amount");
      return;
    }
    const payload = {
      name: name.trim(),
      targetAmount: Math.round(targetNum * 100) / 100,
      currentAmount: isNaN(currentNum) ? 0 : Math.round(currentNum * 100) / 100,
      deadline: deadline || undefined,
    };
    if (editing) {
      updateGoal(editing.id, payload);
      toast.success("Goal updated");
    } else {
      addGoal(payload);
      toast.success("Goal created");
    }
    closeGoalEditor();
  }

  return (
    <Dialog open={open} onOpenChange={(next) => !next && closeGoalEditor()}>
      <DialogContent className="sm:max-w-md">
        <DialogHeader>
          <DialogTitle>{editing ? "Edit goal" : "Add goal"}</DialogTitle>
          <DialogDescription>
            {editing
              ? `Edit "${editing.name}"`
              : "Set a savings target to track progress."}
          </DialogDescription>
        </DialogHeader>
        <form onSubmit={onSubmit} className="flex flex-col gap-4">
          <div className="flex flex-col gap-1.5">
            <Label htmlFor="goal-name">Name</Label>
            <Input
              id="goal-name"
              value={name}
              onChange={(e) => setName(e.target.value)}
              placeholder="Emergency fund"
            />
          </div>
          <div className="grid grid-cols-2 gap-3">
            <div className="flex flex-col gap-1.5">
              <Label htmlFor="goal-target">Target</Label>
              <Input
                id="goal-target"
                type="number"
                value={target}
                onChange={(e) => setTarget(e.target.value)}
                placeholder="10000"
              />
            </div>
            <div className="flex flex-col gap-1.5">
              <Label htmlFor="goal-current">Current</Label>
              <Input
                id="goal-current"
                type="number"
                value={current}
                onChange={(e) => setCurrent(e.target.value)}
                placeholder="0"
              />
            </div>
          </div>
          <div className="flex flex-col gap-1.5">
            <Label htmlFor="goal-deadline">Deadline (optional)</Label>
            <Input
              id="goal-deadline"
              type="date"
              value={deadline}
              onChange={(e) => setDeadline(e.target.value)}
            />
          </div>
          <DialogFooter className="flex-row gap-2">
            {editing && (
              <Button
                type="button"
                variant="ghost"
                className="text-destructive"
                onClick={() => {
                  deleteGoal(editing.id);
                  closeGoalEditor();
                  toast.success("Goal deleted");
                }}
              >
                Delete
              </Button>
            )}
            <Button type="button" variant="ghost" onClick={closeGoalEditor}>
              Cancel
            </Button>
            <Button type="submit">{editing ? "Save" : "Create"}</Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
