/* A site's share button (the system's share sheet, else copy the address) and copy-on-click of heading links. */
(function () {
  var button = document.getElementById('shareBtn');
  var status = document.getElementById('shareStatus');
  function copy(address) {
    if (!navigator.clipboard) return;
    navigator.clipboard.writeText(address).then(function () {
      if (!button || !status) return;
      status.textContent = button.getAttribute('data-copied');
      setTimeout(function () { status.textContent = ''; }, 2000);
    }, function () {});
  }
  if (button && (navigator.share || navigator.clipboard)) {
    button.hidden = false;
    button.addEventListener('click', function () {
      if (navigator.share) navigator.share({ title: document.title, url: location.href }).catch(function () {});
      else copy(location.href);
    });
  }
  document.addEventListener('click', function (e) {
    var link = e.target.closest && e.target.closest('a.anchor');
    if (link) copy(link.href);
  });
})();
