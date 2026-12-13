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
  },
};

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
