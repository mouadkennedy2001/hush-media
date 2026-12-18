(function () {
  var box = document.getElementById("downloads");
  var hint = document.getElementById("toolsHint");

  window.hushRenderDownloads = function (items) {
    if (!items || !items.length) {
      box.innerHTML = '<div class="empty"><span class="empty-icon">' + window.hushIcon("download") +
        '</span>لا توجد تنزيلات بعد</div>';
      return;
    }
    box.innerHTML = "";
    items.forEach(function (d) {
      var el = document.createElement("div");
      el.className = "dl-item";
      var pct = Math.max(0, Math.min(100, Number(d.progress) || 0));
      el.innerHTML =
        '<span class="glyph">' + window.hushIcon(d.kind === "video" ? "play" : "file") + '</span>' +
        '<div class="info"><strong></strong><small></small><div class="bar"><i></i></div></div>';
      var name = el.querySelector("strong");
      name.textContent = d.name || d.url;
      name.title = d.name || d.url;
      el.querySelector("small").textContent = Math.round(pct) + "% — " + (d.status || "");
      el.querySelector(".bar i").style.width = pct + "%";
      box.appendChild(el);
    });
  };

  function refresh() {
    window.hushInvoke("list_downloads").then(window.hushRenderDownloads).catch(function () {});
  }

  window.hushInvoke("tools_status").then(function (t) {
    hint.classList.add(t.yt_dlp && t.ffmpeg ? "ok" : "warn");
    hint.textContent = t.yt_dlp && t.ffmpeg
      ? "yt-dlp و ffmpeg جاهزان."
      : (t.yt_dlp ? "yt-dlp جاهز — ffmpeg غير موجود." : "الأدوات غير مثبّتة. ثبّتها من الإعدادات.");
  }).catch(function () { hint.textContent = "تعذّر التحقق من الأدوات."; });

  document.getElementById("getVideo").onclick = function () {
    var url = document.getElementById("videoUrl").value.trim();
    var quality = document.getElementById("quality").value;
    if (!url) { window.hushToast("الصق رابط الفيديو أولاً"); return; }
    window.hushInvoke("download_video", { url: url, quality: quality })
      .then(function () { window.hushToast("بدأ التنزيل"); document.getElementById("videoUrl").value = ""; refresh(); })
      .catch(window.hushFail);
  };
  document.getElementById("openFolder").onclick = function () {
    window.hushInvoke("open_downloads_folder").catch(window.hushFail);
  };
  document.getElementById("clear").onclick = function () {
    window.hushInvoke("clear_downloads").then(refresh).catch(window.hushFail);
  };

  refresh();
  setInterval(refresh, 600);
})();
