(function () {
  var fields = {
    adblock: document.getElementById("adblock"),
    lockdown: document.getElementById("lockdown"),
    lowRam: document.getElementById("lowRam"),
    theme: document.getElementById("theme"),
    blocklist: document.getElementById("blocklist"),
    downloadDir: document.getElementById("downloadDir")
  };
  var toolsState = document.getElementById("toolsState");

  window.hushInvoke("get_settings").then(function (s) {
    fields.adblock.checked = !!s.adblock;
    fields.lockdown.checked = !!s.lockdown;
    fields.lowRam.checked = !!s.lowRam;
    fields.theme.value = s.theme || "dark";
    fields.blocklist.value = s.blocklist || "";
    fields.downloadDir.value = s.download_dir || "";
    document.documentElement.dataset.theme = fields.theme.value;
  }).catch(window.hushFail);

  document.getElementById("save").onclick = function () {
    var payload = {
      adblock: fields.adblock.checked,
      lockdown: fields.lockdown.checked,
      low_ram: fields.lowRam.checked,
      theme: fields.theme.value,
      blocklist: fields.blocklist.value,
      download_dir: fields.downloadDir.value.trim()
    };
    localStorage.setItem("hush-theme", payload.theme);
    window.hushInvoke("set_settings", { settings: payload })
      .then(function () { window.hushToast("تم حفظ الإعدادات"); })
      .catch(window.hushFail);
  };

  document.getElementById("installTools").onclick = function () {
    toolsState.textContent = "جارٍ التنزيل… قد يستغرق دقيقة.";
    window.hushInvoke("ensure_tools")
      .then(function () {
        toolsState.textContent = "جاهز: yt-dlp و ffmpeg";
        toolsState.classList.add("ok");
        window.hushToast("تم تثبيت الأدوات");
      })
      .catch(function (e) {
        toolsState.textContent = String((e && e.message) || e);
        toolsState.classList.add("warn");
        window.hushFail(e);
      });
  };

  window.hushInvoke("tools_status").then(function (t) {
    toolsState.textContent = t.yt_dlp && t.ffmpeg
      ? "yt-dlp و ffmpeg مثبّتان"
      : "يُطلب التثبيت عند أول تنزيل فيديو";
    toolsState.classList.add(t.yt_dlp && t.ffmpeg ? "ok" : "warn");
  }).catch(function () {});
})();
