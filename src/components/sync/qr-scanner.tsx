import jsQR from "jsqr";
import { useEffect, useRef } from "react";

/**
 * Camera QR scanner for the sync dialog. It streams video into a hidden
 * canvas (allocated once), reads frames at ~10fps into the same `ImageData`,
 * and calls `onDetect` with the first decoded string, then stops.
 */
export function QrScanner({
  onDetect,
}: {
  onDetect: (text: string) => void;
}) {
  const videoRef = useRef<HTMLVideoElement>(null);
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const onDetectRef = useRef(onDetect);

  // Always call the latest handler without restarting the camera on re-render.
  useEffect(() => {
    onDetectRef.current = onDetect;
  }, [onDetect]);

  useEffect(() => {
    const video = videoRef.current;
    const canvas = canvasRef.current;
    if (!video || !canvas) return;
    const ctx = canvas.getContext("2d", { willReadFrequently: true });
    if (!ctx) return;

    let cancelled = false;
    let stream: MediaStream | null = null;
    let image: ImageData | null = null;
    let timer = 0;

    const tick = () => {
      if (cancelled) return;
      if (video.readyState === video.HAVE_ENOUGH_DATA) {
        const width = video.videoWidth;
        const height = video.videoHeight;
        if (width > 0 && height > 0) {
          if (!image || image.width !== width || image.height !== height) {
            canvas.width = width;
            canvas.height = height;
            image = ctx.createImageData(width, height);
          }
          ctx.drawImage(video, 0, 0, width, height);
          ctx.getImageData(0, 0, width, height, image);
          const code = jsQR(image.data, width, height);
          if (code?.data) {
            onDetectRef.current(code.data);
            return;
          }
        }
      }
      timer = window.setTimeout(tick, 100);
    };

    navigator.mediaDevices
      .getUserMedia({
        video: { facingMode: "environment" },
        audio: false,
      })
      .then((s) => {
        if (cancelled) {
          s.getTracks().forEach((t) => t.stop());
          return;
        }
        stream = s;
        video.srcObject = s;
        void video.play().catch(() => {});
        tick();
      })
      .catch(() => {
        // Permission denied or no camera: leave the dialog usable — the
        // pairing code can still be typed.
      });

    return () => {
      cancelled = true;
      window.clearTimeout(timer);
      stream?.getTracks().forEach((t) => t.stop());
      if (video.srcObject) video.srcObject = null;
    };
  }, []);

  return (
    <div className="grid justify-items-center gap-2">
      <video
        ref={videoRef}
        playsInline
        muted
        className="w-full rounded-lg border border-border bg-black object-cover"
      />
      <canvas ref={canvasRef} className="hidden" />
      <p className="text-xs text-muted-foreground">
        Point the camera at the pairing code on the other device.
      </p>
    </div>
  );
}
