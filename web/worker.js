// worker.js - ViScript playground prototype (Phương án A1, spike W1).
//
// Worker biên dịch vis-wasm-run.wasm MỘT lần (ở lần init), rồi mỗi lượt chạy dựng
// một WASI host + instance khách mới qua @bjorn3/browser_wasi_shim (đã vendor ở
// ./vendor/wasi-shim/). stdin của khách = toàn văn source cho chế độ --stdin của
// vis-wasm-run (đọc tới EOF rồi thôi - không có nhập tương tác trong MVP); env rỗng;
// không preopen nên std.fs bị khách từ chối VS0604, net/proc/sqlite bị host từ chối.
// Đầu ra mỗi luồng chỉ giữ tối đa outCap byte đầu (cờ truncated nếu vượt).
import { WASI, WASIProcExit, File, OpenFile, ConsoleStdout }
  from "./vendor/wasi-shim/index.js";

// Trần đầu ra nhận từ main thread qua init.outCapBytes (playground.json);
// mặc định 256 KiB nếu main thread không gửi.
let outCap = 256 * 1024;
let guestModule = null;

function makeSink(cap) {
  const chunks = [];
  let stored = 0;
  let total = 0;
  return {
    write(chunk) {
      total += chunk.length;
      if (stored < cap) {
        const keep = Math.min(chunk.length, cap - stored);
        chunks.push(chunk.subarray(0, keep));
        stored += keep;
      }
    },
    finish() {
      const buf = new Uint8Array(stored);
      let off = 0;
      for (const c of chunks) { buf.set(c, off); off += c.length; }
      return {
        text: new TextDecoder().decode(buf),
        truncated: total > cap,
        total,
      };
    },
  };
}

function loiTaiWasm(status, url) {
  const e = new Error("HTTP " + status + " loading wasm: " + url);
  e.code = "wasmLoadError";
  e.status = status;
  e.url = url;
  return e;
}

async function compileGuest(wasmUrl) {
  const resp = await fetch(wasmUrl);
  if (!resp.ok) throw loiTaiWasm(resp.status, wasmUrl);
  const type = resp.headers.get("content-type") || "";
  // Máy chủ ViScript thuần (web/server): thân wasm đi qua base64 dạng text "b64:<...>"
  // vì http.serve của ViScript chỉ trả thân str - xem web/server/README.md.
  if (type.includes("text/plain")) {
    const text = await resp.text();
    if (text.startsWith("b64:")) {
      const bin = atob(text.slice(4));
      const bytes = new Uint8Array(bin.length);
      for (let i = 0; i < bin.length; i++) bytes[i] = bin.charCodeAt(i);
      return WebAssembly.compile(bytes);
    }
  }
  if (typeof WebAssembly.compileStreaming === "function" && type.includes("wasm")) {
    return WebAssembly.compileStreaming(resp);
  }
  return WebAssembly.compile(await resp.arrayBuffer());
}

self.onmessage = async (ev) => {
  const msg = ev.data || {};
  try {
    if (msg.type === "init") {
      if (Number.isFinite(msg.outCapBytes) && msg.outCapBytes > 0) {
        outCap = Math.floor(msg.outCapBytes);
      }
      const t0 = performance.now();
      try {
        guestModule = await compileGuest(msg.wasmUrl);
      } catch (e) {
        // compileStreaming có thể hỏng khi server không trả application/wasm:
        // thử lại bằng compile(arrayBuffer) trước khi báo lỗi.
        const resp = await fetch(msg.wasmUrl);
        if (!resp.ok) throw loiTaiWasm(resp.status, msg.wasmUrl);
        guestModule = await WebAssembly.compile(await resp.arrayBuffer());
      }
      self.postMessage({
        type: "ready",
        compileMs: Math.round(performance.now() - t0),
      });
      return;
    }

    if (msg.type === "run") {
      if (!guestModule) { const e = new Error("worker not ready"); e.code = "workerNotReady"; throw e; }
      const out = makeSink(outCap);
      const err = makeSink(outCap);
      const srcBytes = new TextEncoder().encode(msg.source || "");
      // Dữ liệu nhập của chương trình (tuỳ chọn): đi qua env VIS_INPUT để host
      // WASM phục vụ io.read_line/io.read_stdin; stdin fd0 vẫn là mã nguồn.
      const inputText = typeof msg.input === "string" ? msg.input.replace(/\0/g, "") : "";
      if (new TextEncoder().encode(inputText).length > 65536) {
        const e = new Error("input exceeds 64 KiB"); e.code = "inputTooLarge"; throw e;
      }
      const diagLang = ["vi", "en", "ja", "zh", "ko"].includes(msg.lang) ? msg.lang : "vi";
      const wasi = new WASI(
        ["vis-wasm-run", msg.engine === "vm" ? "--vm" : "--interp", "--stdin"],
        [...(inputText ? [`VIS_INPUT=${inputText}`] : []), `VIS_LANG=${diagLang}`],
        [
          new OpenFile(new File(srcBytes, { readonly: true })),
          new ConsoleStdout((chunk) => out.write(chunk)),
          new ConsoleStdout((chunk) => err.write(chunk)),
        ],
      );
      const t0 = performance.now();
      const instance = await WebAssembly.instantiate(guestModule, {
        wasi_snapshot_preview1: wasi.wasiImport,
      });
      let exit;
      try {
        exit = wasi.start(instance);
      } catch (e) {
        // wasi.start() của shim vốn bắt WASIProcExit và trả mã; bắt lại ở đây
        // làm lưới dự phòng nếu đường thoát đổi.
        if (e instanceof WASIProcExit) exit = e.code;
        else throw e;
      }
      const so = out.finish();
      const se = err.finish();
      self.postMessage({
        type: "run-done",
        id: msg.id,
        exit,
        stdout: so.text,
        stderr: se.text,
        truncatedOut: so.truncated,
        truncatedErr: se.truncated,
        runMs: Math.round(performance.now() - t0),
      });
      return;
    }
  } catch (e) {
    self.postMessage({
      type: msg.type === "run" ? "run-error" : "init-error",
      id: msg.id ?? null,
      code: (e && e.code) || null,
      status: (e && e.status) || null,
      url: (e && e.url) || null,
      message: String((e && e.message) || e),
    });
  }
};
