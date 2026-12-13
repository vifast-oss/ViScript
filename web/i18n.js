// SPDX-License-Identifier: MIT OR Apache-2.0
// i18n.js — từ điển chuỗi UI dùng chung cho playground/widget (ST-829, VD-863).
// Ngôn ngữ trang đọc từ <html lang>; các tệp JS dùng chung không nhân bản theo ngôn ngữ.

export const LANGS = ["vi", "en", "ja"];

export function pageLang() {
  const raw = (document.documentElement.lang || "vi").toLowerCase();
  const base = raw.split("-")[0];
  return LANGS.includes(base) ? base : "vi";
}

const STRINGS = {
  vi: {
    ready: "sẵn sàng",
    running: "đang chạy…",
    timeout: "timeout, đang tạo worker mới…",
    timeoutText: "Quá %s giây, lượt chạy đã bị dừng. Hãy thử lại.",
    runError: "lượt chạy lỗi",
    workerInitError: "worker khởi tạo lỗi",
    workerNotReady: "worker chưa init xong",
    copyCode: "Sao chép mã",
    copiedCode: "Đã chép mã",
    copyFailed: "Lỗi chép mã",
    copied: "Đã chép",
    menuOpen: "Mở menu",
    menuClose: "Đóng menu",
    resetDone: "đã đặt lại mã gốc",
    tryHere: "Chạy thử ngay trên trang này",
    wasmNoInstall: "WASM · không cần cài đặt",
    sourceLabel: "Mã nguồn ViScript",
    runTitle: "Chạy (Ctrl+Enter)",
    runSource: "Chạy mã nguồn",
    sourceTooLarge: "source vượt %s byte, không gửi lên worker",
    startingWorker: "đang khởi tạo worker…",
    runDone: "Chạy xong",
    runFailed: "Chạy lỗi (exit %s), xem stderr",
    runErrorWorkerAlive: "lượt chạy lỗi (worker vẫn sống)",
    workerCreateError: "không tạo được worker: %s",
    inputTooLarge: "dữ liệu đầu vào vượt trần 64 KiB, hãy rút gọn ô nhập",
    compileReady: "sẵn sàng (compile wasm %s ms)",
    closed: "đã đóng",
    incomplete: "chưa xong, gõ tiếp",
    tooLong: "quá dài",
    loadingWorker: "đang tải worker…",
    timeoutNotCommitted: "timeout, chưa chốt",
    runErrorNotCommitted: "lượt chạy lỗi, chưa chốt",
    errorNotCommitted: "lỗi (exit %s), chưa chốt",
    copyFailedShort: "Lỗi chép",
  },
  en: {
    ready: "ready",
    running: "running…",
    timeout: "timeout, respawning worker…",
    timeoutText: "Exceeded %s seconds, run stopped. Please try again.",
    runError: "run error",
    workerInitError: "worker failed to start",
    workerNotReady: "worker not initialized yet",
    copyCode: "Copy code",
    copiedCode: "Code copied",
    copyFailed: "Copy failed",
    copied: "Copied",
    menuOpen: "Open menu",
    menuClose: "Close menu",
    resetDone: "source reset",
    tryHere: "Try it right on this page",
    wasmNoInstall: "WASM · no install",
    sourceLabel: "ViScript source",
    runTitle: "Run (Ctrl+Enter)",
    runSource: "Run source code",
    sourceTooLarge: "source exceeds %s bytes, not sent to the worker",
    startingWorker: "starting worker…",
    runDone: "Run finished",
    runFailed: "Run failed (exit %s), see stderr",
    runErrorWorkerAlive: "run error (worker still alive)",
    workerCreateError: "could not create worker: %s",
    inputTooLarge: "input data exceeds the 64 KiB cap, please shorten the input box",
    compileReady: "ready (wasm compiled in %s ms)",
    closed: "closed",
    incomplete: "incomplete, keep typing",
    tooLong: "too long",
    loadingWorker: "loading worker…",
    timeoutNotCommitted: "timeout, not committed",
    runErrorNotCommitted: "run error, not committed",
    errorNotCommitted: "error (exit %s), not committed",
    copyFailedShort: "Copy failed",
  },
  ja: {
    ready: "準備完了",
    running: "実行中…",
    timeout: "タイムアウト、新しいworkerを作成中…",
    timeoutText: "%s秒を超えたため実行を停止しました。もう一度お試しください。",
    runError: "実行エラー",
    workerInitError: "workerの初期化に失敗しました",
    workerNotReady: "workerはまだ初期化されていません",
    copyCode: "コードをコピー",
    copiedCode: "コピー済み",
    copyFailed: "コピー失敗",
    copied: "コピー済み",
    menuOpen: "メニューを開く",
    menuClose: "メニューを閉じる",
    resetDone: "元のコードに戻しました",
    tryHere: "このページで今すぐ試す",
    wasmNoInstall: "WASM · インストール不要",
    sourceLabel: "ViScriptソース",
    runTitle: "実行（Ctrl+Enter）",
    runSource: "ソースを実行",
    sourceTooLarge: "ソースが%sバイトを超えたためworkerに送信しません",
    startingWorker: "workerを初期化中…",
    runDone: "実行完了",
    runFailed: "実行エラー（exit %s）、stderrを確認してください",
    runErrorWorkerAlive: "実行エラー（workerは稼働中）",
    workerCreateError: "workerを作成できませんでした: %s",
    inputTooLarge: "入力データが64 KiBの上限を超えています。入力を短くしてください",
    compileReady: "準備完了（wasmコンパイル %s ms）",
    closed: "閉じました",
    incomplete: "未完成です。続けて入力してください",
    tooLong: "長すぎます",
    loadingWorker: "workerを読み込み中…",
    timeoutNotCommitted: "タイムアウト、未確定",
    runErrorNotCommitted: "実行エラー、未確定",
    errorNotCommitted: "エラー（exit %s）、未確定",
    copyFailedShort: "コピー失敗",
  },
};

export function tf(key, ...args) {
  let out = t(key);
  for (const a of args) out = out.replace("%s", String(a));
  return out;
}

export function t(key, lang = pageLang()) {
  const table = STRINGS[lang] || STRINGS.vi;
  return table[key] ?? STRINGS.vi[key] ?? key;
}

// Áp chuỗi dịch cho các phần tử tĩnh khai báo data-i18n / data-i18n-aria trên trang.
export function applyStaticI18n(root = document) {
  const lang = pageLang();
  root.querySelectorAll("[data-i18n]").forEach((e) => {
    e.textContent = t(e.dataset.i18n, lang);
  });
  root.querySelectorAll("[data-i18n-aria]").forEach((e) => {
    e.setAttribute("aria-label", t(e.dataset.i18nAria, lang));
  });
}
