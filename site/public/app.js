/* The browser shows the loading screen before it downloads the Rust application. */
const loading = document.getElementById('boot');
const progress = loading.querySelector('progress');
const message = document.getElementById('boot-message');

async function fetchWasmWithProgress(url) {
  const response = await fetch(url);
  if (!response.ok) {
    throw new Error(`Failed to fetch ${url}: HTTP ${response.status}`);
  }
  const total = Number(response.headers.get('content-length')) || 0;
  const encoding = response.headers.get('content-encoding');
  if (!response.body || total <= 0 || (encoding && encoding !== 'identity')) {
    return response;
  }
  let loaded = 0;
  progress.max = 100;
  progress.value = 0;
  const reader = response.body.getReader();
  const stream = new ReadableStream({
    async pull(controller) {
      const { done, value } = await reader.read();
      if (done) {
        progress.value = 100;
        message.textContent = 'Initializing interactive charts…';
        controller.close();
        return;
      }
      loaded += value.byteLength;
      const pct = Math.min(100, Math.round((loaded / total) * 100));
      progress.value = pct;
      message.textContent = `Downloading chart engine… ${pct}%`;
      controller.enqueue(value);
    },
    cancel(reason) {
      return reader.cancel(reason);
    },
  });
  return new Response(stream, {
    status: response.status,
    statusText: response.statusText,
    headers: { 'Content-Type': 'application/wasm' },
  });
}

try {
  const wasm = await import('./pkg/kartis_site.js');
  const wasmUrl = new URL('./pkg/kartis_site_bg.wasm', import.meta.url);
  await wasm.default({ module_or_path: await fetchWasmWithProgress(wasmUrl) });
  wasm.start_showcase();
  // The same observable API is used by the browser acceptance suite and by embeds.
  window.kartisExplorer = Object.freeze({
    catalog: JSON.parse(wasm.catalog_json()),
    select: wasm.open_chart,
    showGallery: wasm.open_gallery,
    pause: wasm.pause_updates,
    randomize: wasm.shuffle_data,
    snapshot: () => JSON.parse(wasm.gallery_snapshot()),
    targetSvg: wasm.export_svg,
    input: () => JSON.parse(wasm.input_json()),
  });
  loading.remove();
} catch (error) {
  console.error(error);
  loading.setAttribute('aria-busy', 'false');
  document.getElementById('boot-title').textContent = 'Kartis could not start';
  message.textContent = 'Check your connection and try loading the chart explorer again.';
  progress.hidden = true;
  const retry = document.getElementById('boot-retry');
  retry.hidden = false;
  retry.addEventListener('click', () => location.reload());
}
