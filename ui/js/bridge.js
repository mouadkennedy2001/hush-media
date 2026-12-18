(function () {
  function invoke(cmd, args) {
    var internals = window.__TAURI_INTERNALS__;
    if (!internals || typeof internals.invoke !== "function") {
      return Promise.reject(new Error("Tauri bridge is not ready"));
    }
    return internals.invoke(cmd, args || {});
  }

  window.hushInvoke = invoke;

  window.hushToast = function (message) {
    var el = document.querySelector(".toast");
    if (!el) {
      el = document.createElement("div");
      el.className = "toast";
      document.body.appendChild(el);
    }
    el.textContent = message;
    el.classList.add("show");
    clearTimeout(el._timer);
    el._timer = setTimeout(function () { el.classList.remove("show"); }, 2600);
  };

  window.hushFail = function (err) {
    window.hushToast(typeof err === "string" ? err : (err && err.message) || "حدث خطأ");
  };

  window.hushSVG = {
    back: '<svg viewBox="0 0 24 24"><path d="M15 18l-6-6 6-6"/></svg>',
    forward: '<svg viewBox="0 0 24 24"><path d="M9 18l6-6-6-6"/></svg>',
    reload: '<svg viewBox="0 0 24 24"><path d="M20 11a8 8 0 1 0-2.3 5.7"/><path d="M20 5v6h-6"/></svg>',
    lock: '<svg viewBox="0 0 24 24"><rect x="5" y="11" width="14" height="9" rx="2"/><path d="M8 11V7a4 4 0 0 1 8 0v4"/></svg>',
    home: '<svg viewBox="0 0 24 24"><path d="M3 10.5 12 3l9 7.5"/><path d="M5.5 9v11h13V9"/><path d="M9.5 20v-6h5v6"/></svg>',
    download: '<svg viewBox="0 0 24 24"><path d="M12 3v12"/><path d="m7 10 5 5 5-5"/><path d="M4 20h16"/></svg>',
    settings: '<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="3.2"/><path d="M19.2 14.4a1.6 1.6 0 0 0 .32 1.77l.05.05-1.9 1.9-.05-.05a1.6 1.6 0 0 0-1.77-.32 1.6 1.6 0 0 0-1 1.47V19.3h-2.7v-.05a1.6 1.6 0 0 0-1-1.47 1.6 1.6 0 0 0-1.77.32l-.05.05-1.9-1.9.05-.05a1.6 1.6 0 0 0 .32-1.77 1.6 1.6 0 0 0-1.47-1H6.4v-2.7h.05a1.6 1.6 0 0 0 1.47-1 1.6 1.6 0 0 0-.32-1.77l-.05-.05 1.9-1.9.05.05a1.6 1.6 0 0 0 1.77.32 1.6 1.6 0 0 0 1-1.47V6.4h2.7v.05a1.6 1.6 0 0 0 1 1.47 1.6 1.6 0 0 0 1.77-.32l.05-.05 1.9 1.9-.05.05a1.6 1.6 0 0 0-.32 1.77 1.6 1.6 0 0 0 1.47 1h.05v2.7h-.05a1.6 1.6 0 0 0-1.42 1.03z"/></svg>',
    minimize: '<svg viewBox="0 0 24 24"><path d="M5 12h14"/></svg>',
    maximize: '<svg viewBox="0 0 24 24"><rect x="5" y="5" width="14" height="14" rx="1.5"/></svg>',
    close: '<svg viewBox="0 0 24 24"><path d="M6 6l12 12M18 6 6 18"/></svg>',
    plus: '<svg viewBox="0 0 24 24"><path d="M12 5v14M5 12h14"/></svg>',
    file: '<svg viewBox="0 0 24 24"><path d="M6 3h8l4 4v14H6z"/><path d="M14 3v5h4"/></svg>',
    play: '<svg viewBox="0 0 24 24"><path d="M8 5v14l11-7z"/></svg>',
    instagram: '<svg viewBox="0 0 24 24"><rect x="3" y="3" width="18" height="18" rx="5.5"/><circle cx="12" cy="12" r="4"/><circle cx="17.4" cy="6.6" r="1.1" fill="currentColor" stroke="none"/></svg>',
    youtube: '<svg viewBox="0 0 24 24"><rect x="2.5" y="5.5" width="19" height="13" rx="4"/><path d="M10.5 9 16 12l-5.5 3z" fill="currentColor" stroke="none"/></svg>',
    tiktok: '<svg viewBox="0 0 24 24"><path d="M14 3v11.3a3.8 3.8 0 1 1-3.8-3.8c.44 0 .86.07 1.25.21V7.7a6.7 6.7 0 1 0 6.35 6.5V8.4a5.3 5.3 0 0 0 3.1 1V6.2A3.6 3.6 0 0 1 17.6 3z" fill="currentColor" stroke="none"/></svg>',
    facebook: '<svg viewBox="0 0 24 24"><path d="M13.4 21v-8h2.7l.4-3.1h-3.1V8.1c0-.9.25-1.5 1.55-1.5h1.6V3.9c-.28-.04-1.2-.12-2.3-.12-2.6 0-4.4 1.6-4.4 4.5v2.3H8v3.1h2.35V21z" fill="currentColor" stroke="none"/></svg>',
    github: '<svg viewBox="0 0 24 24"><path d="M12 2.6a9.4 9.4 0 0 0-3 18.3c.47.1.64-.2.64-.45v-1.8c-2.6.56-3.15-1.1-3.15-1.1-.43-1.1-1.04-1.4-1.04-1.4-.86-.58.06-.57.06-.57.95.07 1.45.97 1.45.97.84 1.45 2.2 1.03 2.74.79.09-.61.33-1.03.6-1.27-2.1-.24-4.3-1.05-4.3-4.68 0-1.03.37-1.88.98-2.54-.1-.24-.42-1.2.09-2.5 0 0 .8-.26 2.6.97a9 9 0 0 1 4.73 0c1.8-1.23 2.6-.97 2.6-.97.51 1.3.19 2.26.09 2.5.61.66.98 1.51.98 2.54 0 3.64-2.2 4.44-4.31 4.67.34.3.64.87.64 1.76v2.6c0 .25.17.56.65.45A9.4 9.4 0 0 0 12 2.6z" fill="currentColor" stroke="none"/></svg>'
  };

  window.hushIcon = function (name) {
    return window.hushSVG[name] || "";
  };

  window.hushPaintIcons = function (root) {
    var scope = root || document;
    var nodes = scope.querySelectorAll ? scope.querySelectorAll("[data-icon]") : [];
    Array.prototype.forEach.call(nodes, function (el) {
      var key = el.getAttribute("data-icon");
      if (!el.firstChild) el.innerHTML = window.hushIcon(key);
    });
  };

  document.addEventListener("DOMContentLoaded", function () {
    window.hushPaintIcons(document);
  });
})();
