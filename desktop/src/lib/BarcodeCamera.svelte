<script lang="ts">
  import { tx } from './i18n.svelte';
  import Dialog from './Dialog.svelte';
  import Icon from './Icon.svelte';
  import * as api from './api';
  import { retailDetector, type Detector } from './barcodeDetector';

  let { onfound, onclose }: {
    onfound: (code: string) => void;
    onclose: () => void;
  } = $props();

  let videoEl: HTMLVideoElement | undefined = $state();
  let phase: 'starting' | 'scanning' | 'error' = $state('starting');
  let message = $state(tx('Starting camera…'));

  function friendlyCameraError(e: unknown): string {
    const name = typeof e === 'object' && e !== null && 'name' in e ? String((e as { name?: unknown }).name) : '';
    if (name === 'NotAllowedError' || name === 'PermissionDeniedError') {
      return tx('Camera access was declined. Allow camera permission in your browser, or use Photos to pick a picture instead.');
    }
    if (name === 'NotFoundError' || name === 'DevicesNotFoundError') {
      return tx('No camera was found on this device. Use Photos to pick a picture instead.');
    }
    if (name === 'NotReadableError' || name === 'TrackStartError') {
      return tx('Your camera is in use by another app. Close it or use Photos to pick a picture instead.');
    }
    return tx('Couldn’t open the camera. Use Photos to pick a picture instead.');
  }

  $effect(() => {
    let closed = false;
    let stream: MediaStream | null = null;
    let videoTrack: MediaStreamTrack | null = null;
    let timer = 0;
    const canvas = document.createElement('canvas');
    const ctx = canvas.getContext('2d');

    const onTrackEnded = () => {
      if (closed) return;
      stopAll();
      phase = 'error';
      message = tx('The camera disconnected. Use Photos to pick a picture instead.');
    };

    const stopAll = () => {
      clearTimeout(timer);
      timer = 0;
      if (videoTrack) {
        videoTrack.removeEventListener('ended', onTrackEnded);
        videoTrack = null;
      }
      if (stream) {
        for (const t of stream.getTracks()) t.stop();
        stream = null;
      }
      if (videoEl) videoEl.srcObject = null;
    };

    // the browser's own barcode reader where there is one (Android: picture bytes can't reach Rust there); set before scanning
    let reader: Detector | null = null;

    const scheduleNext = () => {
      if (closed) return;
      // the browser's reader takes a frame in milliseconds; the crate's needs each frame sent as a picture
      timer = window.setTimeout(scanFrame, reader ? 200 : 600);
    };

    const found = (code: string) => {
      stopAll();
      closed = true;
      onfound(code);
    };

    const scanFrame = async () => {
      if (closed || !videoEl || !ctx) return;
      if (videoEl.readyState < 2 || videoEl.videoWidth === 0 || videoEl.videoHeight === 0) {
        scheduleNext();
        return;
      }
      try {
        if (reader) {
          const code = await api.readBarcode(reader, videoEl);
          if (closed) return;
          if (code) return found(code);
          scheduleNext();
          return;
        }
        const maxSide = 1280;
        const longest = Math.max(videoEl.videoWidth, videoEl.videoHeight);
        const scale = longest > maxSide ? maxSide / longest : 1;
        canvas.width = Math.max(1, Math.round(videoEl.videoWidth * scale));
        canvas.height = Math.max(1, Math.round(videoEl.videoHeight * scale));
        ctx.drawImage(videoEl, 0, 0, canvas.width, canvas.height);

        const blob = await new Promise<Blob | null>((ok) => canvas.toBlob(ok, 'image/jpeg', 0.9));
        if (closed) return;
        if (blob) {
          const bytes = new Uint8Array(await blob.arrayBuffer());
          if (closed) return;
          const code = await api.barcodeBytes(bytes);
          if (closed) return;
          if (code) return found(code);
        }
      } catch {
        // Transient frame error: try the next frame.
      }
      if (!closed) scheduleNext();
    };

    const onVisibility = () => {
      // not while the camera is still starting: Android's permission prompt hides the page for a moment
      if (document.hidden && !closed && phase !== 'starting') {
        stopAll();
        closed = true;
        onclose();
      }
    };
    document.addEventListener('visibilitychange', onVisibility);

    const open = (pick: MediaTrackConstraints) =>
      navigator.mediaDevices.getUserMedia({ video: { ...pick, width: { ideal: 1280 }, height: { ideal: 720 } }, audio: false });
    const focusModes = (s: MediaStream) =>
      (s.getVideoTracks()[0]?.getCapabilities?.() as (MediaTrackCapabilities & { focusMode?: string[] }) | undefined)?.focusMode;

    // Phones with several back cameras (Samsung) give the ultra-wide one for 'environment', and it can't focus, so a
    // barcode held close is never sharp. When the camera says it has no autofocus, use another back camera that has.
    // Browsers that don't report focus (desktop, iPhone) keep the first camera.
    const focusing = async (first: MediaStream): Promise<MediaStream> => {
      const modes = focusModes(first);
      if (!modes || modes.includes('continuous')) return first;
      const current = first.getVideoTracks()[0]?.getSettings().deviceId;
      const others = (await navigator.mediaDevices.enumerateDevices()).filter(
        (d) => d.kind === 'videoinput' && d.deviceId !== current && (d as InputDeviceInfo).getCapabilities?.().facingMode?.includes('environment'),
      );
      if (!others.length) return first;
      for (const t of first.getTracks()) t.stop(); // a phone opens one camera at a time
      for (const d of others) {
        const s = await open({ deviceId: { exact: d.deviceId } }).catch(() => null);
        if (s && focusModes(s)?.includes('continuous')) return s;
        if (s) for (const t of s.getTracks()) t.stop();
      }
      return open(current ? { deviceId: { exact: current } } : { facingMode: { ideal: 'environment' } });
    };

    (async () => {
      if (!navigator.mediaDevices?.getUserMedia || !ctx) {
        phase = 'error';
        message = tx('This browser doesn’t support live camera scanning. Use Photos to pick a picture instead.');
        return;
      }
      try {
        const s = await focusing(await open({ facingMode: { ideal: 'environment' } }));
        if (closed) {
          for (const t of s.getTracks()) t.stop();
          return;
        }
        stream = s;
        videoTrack = s.getVideoTracks()[0] ?? null;
        videoTrack?.addEventListener('ended', onTrackEnded);
        if (videoEl) {
          videoEl.srcObject = s;
          await videoEl.play().catch(() => {});
        }
        reader = await retailDetector();
        if (closed) {
          stopAll();
          return;
        }
        phase = 'scanning';
        message = tx('Hold a grocery barcode steady in the frame…');
        scheduleNext();
      } catch (e) {
        if (closed) return;
        phase = 'error';
        message = friendlyCameraError(e);
      }
    })();

    return () => {
      closed = true;
      document.removeEventListener('visibilitychange', onVisibility);
      stopAll();
    };
  });
</script>

<Dialog title={tx('Scan a Barcode')} onclose={onclose}>
  <p class="fine privacy">{tx('Camera frames stay on this device and are read locally — nothing is sent anywhere.')}</p>

  {#if phase !== 'error'}
    <div class="stage">
      <!-- svelte-ignore a11y_media_has_caption -->
      <video bind:this={videoEl} autoplay playsinline muted></video>
      <div class="reticle" aria-hidden="true"></div>
    </div>
  {/if}

  <p class="fine status" class:warn={phase === 'error'} role="status" aria-live="polite">
    {#if phase === 'error'}<Icon name="warn" size={14} />{/if}{message}
  </p>

  {#snippet actions()}
    <button type="button" class="btn" onclick={onclose}>{tx('Cancel')}</button>
  {/snippet}
</Dialog>

<style>
  .privacy { margin: 0; }
  .stage {
    position: relative;
    width: 100%;
    aspect-ratio: 4 / 3;
    border-radius: 12px;
    overflow: hidden;
    background: #14110f;
    box-shadow: inset 0 0 0 1px var(--rule);
  }
  video {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }
  .reticle {
    position: absolute;
    inset: 22% 14%;
    border: 2px solid rgba(255, 255, 255, 0.72);
    border-radius: 10px;
    box-shadow: 0 0 0 9999px rgba(20, 17, 15, 0.28);
    pointer-events: none;
  }
  .status {
    margin: 0;
    display: flex;
    align-items: flex-start;
    gap: 6px;
  }
  .status.warn { color: var(--warn); }
  .status :global(svg) { flex: none; margin-top: 2px; }
</style>
