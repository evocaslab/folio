/* Keep a copy of every chart's static drawing for print. Runs before the chart script replaces the drawing. */
(function (d) {
  "use strict";
  d.querySelectorAll("ui-chart [data-ui-chart-plot] > svg").forEach(function (svg) {
    var plot = svg.parentNode;
    var copy = d.createElement("div");
    copy.className = "chart-print";
    copy.appendChild(svg.cloneNode(true));
    plot.parentNode.insertBefore(copy, plot.nextSibling);
  });
})(document);
