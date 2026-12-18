(function () {
  document.getElementById("backIcon").innerHTML = window.hushSVG.back;
  document.getElementById("fwdIcon").innerHTML = window.hushSVG.forward;
  document.getElementById("reloadIcon").innerHTML = window.hushSVG.reload;
  document.getElementById("lockIcon").innerHTML = window.hushSVG.lock;

  var input = document.getElementById("url");
  var chipLabel = document.getElementById("chipLabel");
  var chipDot = document.getElementById("chipDot");
  var lastUrl = null;

  function pretty(url) {
    try {
      var u = new URL(url);
      return u.hostname.replace(/^www\./, "") + (u.pathname === "/" ? "" : u.pathname) + u.search;
    } catch (e) { return url; }
  }

  // Called from Rust after page loads.
  window.hushSetUrl = function (url) {
    if (!url || url.indexOf("hush://") === 0) {
      input.value = "";
      input.placeholder = "instagram.com / youtube.com / tiktok.com / facebook.com / github.com";
    } else {
      input.value = pretty(url);
    }
    lastUrl = input.value;
  };

  window.hushSetContainer = function (name, color) {
    chipLabel.textContent = name || "شخصي";
    if (color) chipDot.style.background = color;
  };

  window.hushSetSize = function () { /* headerbar adapts with flex */ };

  function run(cmd, args) {
    window.hushInvoke(cmd, args).catch(window.hushFail);
  }

  document.getElementById("back").onclick = function () { run("go_back"); };
  document.getElementById("fwd").onclick = function () { run("go_forward"); };
  document.getElementById("reload").onclick = function () { run("reload_page"); };
  document.getElementById("home").onclick = function () { run("go_home"); window.hushSetUrl(""); };
  document.getElementById("downloads").onclick = function () { run("toggle_panel", { which: "downloads-panel" }); };
  document.getElementById("settings").onclick = function () { run("toggle_panel", { which: "settings-panel" }); };
  document.getElementById("min").onclick = function () { run("window_minimize"); };
  document.getElementById("max").onclick = function () { run("window_maximize"); };
  document.getElementById("close").onclick = function () { run("window_close"); };
  chipLabel.parentNode.onclick = function () { run("toggle_panel", { which: "downloads-panel" }); };

  input.addEventListener("keydown", function (e) {
    if (e.key === "Enter") {
      var value = input.value.trim();
      if (!value) return;
      if (!/^https?:\/\//i.test(value)) value = "https://" + value;
      run("navigate", { url: value });
      input.blur();
    }
    if (e.key === "Escape") { input.value = lastUrl || ""; input.blur(); }
  });

  function poll() {
    window.hushInvoke("get_status").then(function (s) {
      if (s && s.url && s.url.indexOf("hush://") !== 0 && document.activeElement !== input) {
        var p = pretty(s.url);
        if (p !== lastUrl) window.hushSetUrl(s.url);
      }
    }).catch(function () {});
  }
  setInterval(poll, 700);
  poll();
})();
