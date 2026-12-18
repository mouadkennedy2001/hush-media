(function () {
  var listEl = document.getElementById("containers");
  var activeId = "";
  var chosenColor = "#3584e4";
  var SITES = {
    instagram: "https://www.instagram.com/",
    youtube: "https://www.youtube.com/",
    tiktok: "https://www.tiktok.com/",
    facebook: "https://www.facebook.com/",
    github: "https://github.com/"
  };
  var COLORS = ["#3584e4", "#33d17a", "#f6d32d", "#f57900", "#ed333b", "#a56de2", "#26a269", "#9141ac"];

  function render(containers) {
    listEl.innerHTML = "";
    containers.forEach(function (c) {
      var btn = document.createElement("button");
      btn.className = "container-item" + (c.id === activeId ? " active" : "");
      btn.dataset.id = c.id;

      var avatar = document.createElement("span");
      avatar.className = "avatar";
      avatar.style.background = c.color || "#3584e4";
      avatar.textContent = (c.name || "?").trim().charAt(0);

      var meta = document.createElement("span");
      meta.className = "meta";
      var strong = document.createElement("strong");
      strong.textContent = c.name;
      var small = document.createElement("small");
      try { small.textContent = new URL(c.url).hostname.replace(/^www\./, ""); }
      catch (e) { small.textContent = "الرئيسية"; }
      meta.appendChild(strong); meta.appendChild(small);

      var del = document.createElement("button");
      del.className = "icon-btn small del";
      del.title = "حذف الحاوية";
      del.textContent = "×";
      del.onclick = function (e) {
        e.stopPropagation();
        if (!confirm("حذف الحاوية وكل بيانات تسجيل الدخول الخاصة بها؟")) return;
        window.hushInvoke("delete_container", { id: c.id })
          .then(window.hushSetActive)
          .catch(window.hushFail);
      };

      btn.appendChild(avatar); btn.appendChild(meta); btn.appendChild(del);
      btn.onclick = function () {
        window.hushInvoke("switch_container", { id: c.id })
          .then(window.hushSetActive)
          .catch(window.hushFail);
      };
      listEl.appendChild(btn);
    });
  }

  window.hushSetActive = function (id) {
    activeId = id || activeId;
    Array.prototype.forEach.call(listEl.children, function (el) {
      el.classList.toggle("active", el.dataset.id === activeId);
    });
    window.hushInvoke("list_containers").then(render).catch(function () {});
  };

  function refresh() {
    window.hushInvoke("active_container").then(function (id) {
      activeId = id;
      return window.hushInvoke("list_containers");
    }).then(render).catch(window.hushFail);
  }

  document.querySelectorAll(".site-item").forEach(function (btn) {
    btn.onclick = function () {
      var url = SITES[btn.dataset.site];
      window.hushInvoke("navigate", { url: url }).catch(window.hushFail);
    };
  });

  var back = document.getElementById("modalBack");
  var colorsEl = document.getElementById("colors");
  COLORS.forEach(function (color, i) {
    var dot = document.createElement("button");
    dot.className = "color-opt" + (i === 0 ? " sel" : "");
    dot.style.background = color;
    dot.onclick = function () {
      chosenColor = color;
      Array.prototype.forEach.call(colorsEl.children, function (c) { c.classList.remove("sel"); });
      dot.classList.add("sel");
    };
    colorsEl.appendChild(dot);
  });

  document.getElementById("addContainer").onclick = function () { back.classList.add("open"); };
  document.getElementById("cancel").onclick = function () { back.classList.remove("open"); };
  back.onclick = function (e) { if (e.target === back) back.classList.remove("open"); };
  document.getElementById("create").onclick = function () {
    var name = document.getElementById("newName").value.trim();
    var site = document.getElementById("newSite").value;
    if (!name) { window.hushToast("اكتب اسماً للحاوية"); return; }
    var start = SITES[site];
    window.hushInvoke("create_container", { name: name, color: chosenColor, site: site })
      .then(function (list) {
        back.classList.remove("open");
        document.getElementById("newName").value = "";
        var created = list[list.length - 1];
        if (start) {
          return window.hushInvoke("navigate", { url: start }).then(function () { return list; });
        }
        return list;
      })
      .then(function (list) {
        activeId = list[list.length - 1].id;
        render(list);
        window.hushSetActive(activeId);
      })
      .catch(window.hushFail);
  };

  refresh();
  setInterval(function () {
    window.hushInvoke("list_containers").then(function (list) {
      var urls = list.map(function (c) { return c.id + c.url; }).join("|");
      if (urls !== listEl._sig) { listEl._sig = urls; render(list); }
    }).catch(function () {});
  }, 1500);
})();
