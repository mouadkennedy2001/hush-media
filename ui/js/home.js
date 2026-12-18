(function () {
  var SITES = {
    instagram: "https://www.instagram.com/",
    youtube: "https://www.youtube.com/",
    tiktok: "https://www.tiktok.com/",
    facebook: "https://www.facebook.com/",
    github: "https://github.com/"
  };
  document.querySelectorAll(".card[data-site]").forEach(function (card) {
    card.onclick = function () {
      window.hushInvoke("navigate", { url: SITES[card.dataset.site] }).catch(window.hushFail);
    };
  });

  function refreshBadge() {
    window.hushInvoke("list_containers").then(function (list) {
      return window.hushInvoke("active_container").then(function (id) {
        var found = list.filter(function (c) { return c.id === id; })[0];
        var badge = document.getElementById("activeBadge");
        if (found && badge) {
          badge.textContent = "الحاوية: " + found.name;
          document.querySelector(".badge .dot").style.background = found.color || "#3584e4";
        }
      });
    }).catch(function () {});
  }
  refreshBadge();
})();
