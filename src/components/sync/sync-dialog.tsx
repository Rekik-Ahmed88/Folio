import { KeyRound, Keyboard, Loader2, ScanLine, Wifi } from "lucide-react";
import { useEffect, useState } from "react";
import { toast } from "sonner";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { qrSvg } from "@/lib/api";
import {
  cancelHosting,
  connectWithCode,
  finishHosting,
  formatCode,
  isPairingCode,
  normalizeCode,
  startHosting,
  syncErrorMessage,
} from "@/lib/sync";
import { QrScanner } from "./qr-scanner";

type View = "menu" | "host" | "join";

function syncedMessage(added: number): string {
  return `Synced — ${added} new ${added === 1 ? "entry" : "entries"}`;
}

export function SyncDialog({
  open,
  onOpenChange,
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
}) {
  const [view, setView] = useState<View>("menu");
  const [hostCode, setHostCode] = useState<string | null>(null);
  const [hostQr, setHostQr] = useState<string | null>(null);
  const [joinCode, setJoinCode] = useState("");
  const [scanning, setScanning] = useState(false);
  const [connecting, setConnecting] = useState(false);

  // Hosting session: opens with the "host" view and is cancelled the moment
  // the view or the dialog closes (cleanup runs `cancelHosting`, which also
  // wakes a `finishHosting` still waiting for a peer).
  useEffect(() => {
    if (view !== "host" || !open) return;
    let cancelled = false;
    setHostCode(null);
    setHostQr(null);

    (async () => {
      try {
        const code = await startHosting();
        if (cancelled) {
          cancelHosting();
          return;
        }
        setHostCode(code);
        // QR generation is cosmetic — if it fails, the typed code still works.
        try {
          const qr = await qrSvg(formatCode(code));
          if (!cancelled) setHostQr(qr);
        } catch {
          /* fall back to the typed code only */
        }

        const stats = await finishHosting();
        if (cancelled) return;
        toast.success(syncedMessage(stats.added));
        setView("menu");
        onOpenChange(false);
      } catch (error) {
        if (cancelled) return;
        toast.error(syncErrorMessage(error));
        setView("menu");
      }
    })();

    return () => {
      cancelled = true;
      cancelHosting();
    };
  }, [view, open, onOpenChange]);

  const handleOpenChange = (next: boolean) => {
    if (!next) setView("menu");
    onOpenChange(next);
  };

  const stopHosting = () => {
    cancelHosting();
    setView("menu");
  };

  const handleConnect = async (code: string) => {
    if (connecting) return;
    setConnecting(true);
    try {
      const stats = await connectWithCode(code);
      toast.success(syncedMessage(stats.added));
      setView("menu");
      onOpenChange(false);
    } catch (error) {
      toast.error(syncErrorMessage(error));
    } finally {
      setConnecting(false);
    }
  };

  const handleDetect = (data: string) => {
    const code = normalizeCode(data);
    if (!code) {
      toast.error("That doesn't look like a Folio pairing code");
      return;
    }
    setJoinCode(formatCode(code));
    setScanning(false);
    void handleConnect(code);
  };

  return (
    <Dialog open={open} onOpenChange={handleOpenChange}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>Sync devices</DialogTitle>
          <DialogDescription>
            Sync directly with another device on your local network. Transfers
            are end-to-end encrypted.
          </DialogDescription>
        </DialogHeader>

        {view === "menu" && (
          <div className="grid gap-2">
            <Button variant="secondary" onClick={() => setView("host")}>
              <KeyRound /> Create a pairing code
            </Button>
            <Button variant="outline" onClick={() => setView("join")}>
              <Keyboard /> Enter a pairing code
            </Button>
          </div>
        )}

        {view === "host" && (
          <div className="grid justify-items-center gap-3 text-center">
            {hostCode && hostQr ? (
              <>
                <div
                  className="rounded-xl bg-white p-3 shadow-[var(--shadow-border)] [&_svg]:size-44"
                  dangerouslySetInnerHTML={{ __html: hostQr }}
                />
                <p className="select-all font-mono text-3xl font-semibold tracking-[0.18em] text-foreground">
                  {formatCode(hostCode)}
                </p>
                <p className="flex items-center gap-2 text-sm text-muted-foreground">
                  <Loader2 className="size-4 animate-spin" />
                  Waiting for the other device…
                </p>
                <p className="text-xs text-muted-foreground">
                  On the other device, open Sync and choose{" "}
                  <span className="font-medium text-foreground">
                    Enter a pairing code
                  </span>{" "}
                  to scan or type it.
                </p>
              </>
            ) : (
              <p className="flex items-center gap-2 text-sm text-muted-foreground">
                <Loader2 className="size-4 animate-spin" />
                Starting…
              </p>
            )}
            <Button variant="outline" onClick={stopHosting}>
              Cancel
            </Button>
          </div>
        )}

        {view === "join" && (
          <div className="grid gap-2">
            <Input
              placeholder="XXXX-XXXX"
              value={joinCode}
              onChange={(e) => setJoinCode(formatCode(e.target.value))}
              onKeyDown={(e) => {
                if (e.key === "Enter" && isPairingCode(joinCode)) {
                  void handleConnect(joinCode);
                }
              }}
              spellCheck={false}
              autoComplete="off"
              autoCapitalize="characters"
              className="text-center font-mono text-lg tracking-[0.3em]"
            />
            <div className="flex gap-2">
              <Button
                className="flex-1"
                disabled={!isPairingCode(joinCode) || connecting}
                onClick={() => void handleConnect(joinCode)}
              >
                {connecting ? (
                  <Loader2 className="animate-spin" />
                ) : (
                  <Wifi />
                )}
                Connect
              </Button>
              <Button
                variant="outline"
                onClick={() => setScanning((s) => !s)}
              >
                <ScanLine />
                {scanning ? "Stop camera" : "Scan QR"}
              </Button>
            </div>
            {scanning && <QrScanner onDetect={handleDetect} />}
            <Button variant="ghost" onClick={() => setView("menu")}>
              Back
            </Button>
          </div>
        )}
      </DialogContent>
    </Dialog>
  );
}
