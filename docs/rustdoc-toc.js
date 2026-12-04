// A list of the page's headings at the right of a rustdoc page, with the heading being read
// marked. It is added to every page by `task doc` (`--html-in-header`, see Taskfile.yml); rustdoc
// itself only lists the item kinds (Structs, Methods...) in its left sidebar, not the headings of
// the documentation text. The list shows on wide windows only (docs/rustdoc.css).
(function () {
  // The headings worth listing: the page's own sections (Structs, Implementations...) and the
  // headings of the item's documentation. The docs of each method are left out, there are too
  // many of them.
  const SELECTOR = [
    "h2.section-header[id]",
    ".top-doc .docblock :is(h1, h2, h3, h4)[id]",
    "#main-content > .docblock :is(h1, h2, h3, h4)[id]",
  ].join(", ");

  // The text of a heading without the anchor sign rustdoc puts in it.
  function textOf(heading) {
    const copy = heading.cloneNode(true);
    copy.querySelectorAll(".doc-anchor, .anchor").forEach((a) => a.remove());
    return copy.textContent.trim();
  }

  // How deep a heading sits: sections and the top headings of the docs are the first level
  // (rustdoc renders a Markdown `#` as `h2`), each lower heading one more.
  function levelOf(heading) {
    if (heading.classList.contains("section-header")) return 0;
    return Math.max(0, Number(heading.tagName[1]) - 2);
  }

  function build() {
    const main = document.getElementById("main-content");
    if (!main) return;
    const headings = [...main.querySelectorAll(SELECTOR)];
    if (headings.length < 2) return;

    const nav = document.createElement("nav");
    nav.id = "tk-toc";
    nav.setAttribute("aria-label", "On this page");
    const title = document.createElement("div");
    title.className = "tk-toc-title";
    title.textContent = "On this page";
    nav.appendChild(title);

    const links = new Map();
    for (const heading of headings) {
      const link = document.createElement("a");
      link.href = "#" + heading.id;
      link.textContent = textOf(heading);
      link.className = "tk-toc-level-" + Math.min(levelOf(heading), 3);
      nav.appendChild(link);
      links.set(heading, link);
    }
    document.body.appendChild(nav);

    // The heading being read is the last one that has reached the top of the window.
    let current = null;
    function mark() {
      let found = headings[0];
      for (const heading of headings) {
        if (heading.getBoundingClientRect().top > 120) break;
        found = heading;
      }
      if (found === current) return;
      if (current) links.get(current).classList.remove("tk-toc-current");
      current = found;
      const link = links.get(current);
      link.classList.add("tk-toc-current");
      link.scrollIntoView({ block: "nearest" });
    }
    let waiting = false;
    window.addEventListener(
      "scroll",
      () => {
        if (waiting) return;
        waiting = true;
        requestAnimationFrame(() => {
          waiting = false;
          mark();
        });
      },
      { passive: true },
    );
    mark();
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", build);
  } else {
    build();
  }
})();
