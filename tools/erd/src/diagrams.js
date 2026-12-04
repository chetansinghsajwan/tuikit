// Draws each crate's diagram in the browser and lets a box fold its rows (click its title). The
// model of a crate is JSON in the page: the Graphviz text with a marker where a foldable box's label
// goes (`«label:n3»`) and around the port an arrow leaves a row by (`«n3|:m1:e»`), the two labels of
// each foldable box, and the boxes that start folded. Folding a box swaps its label, drops the ports
// of its arrows and lays the graph out again with Viz.js (Graphviz in WebAssembly).

// The Graphviz text for the model with the boxes in `closed` folded.
function erdBuild(model, closed) {
  return model.dot
    .replace(/«label:(n\d+)»/g, (_, id) => model.nodes[id][closed.has(id) ? "closed" : "open"])
    .replace(/«(n\d+)\|([^»]*)»/g, (_, id, port) => (closed.has(id) ? "" : port));
}

if (typeof document !== "undefined") {
  (function () {
    const sections = document.querySelectorAll(".crate-diagram");
    let viz = null;

    // Lays one section out again: the text for its folded boxes, as SVG, in its box.
    function draw(section) {
      const box = section.querySelector(".diagram");
      const state = section.erd;
      const left = box.scrollLeft;
      const top = box.scrollTop;

      try {
        const svg = viz.renderSVGElement(erdBuild(state.model, state.closed));

        svg.querySelectorAll("g.node").forEach((node) => {
          const title = node.querySelector("title");
          const id = title && title.textContent;

          if (!id || !state.model.nodes[id]) {
            return;
          }

          node.classList.add("foldable");
          node.addEventListener("click", (event) => {
            if (event.target.closest("a")) {
              return;
            }

            if (state.closed.has(id)) {
              state.closed.delete(id);
            } else {
              state.closed.add(id);
            }

            draw(section);
          });
        });

        box.replaceChildren(svg);
        box.scrollTo(left, top);
      } catch (error) {
        console.error(error);
        box.textContent = "The diagram could not be drawn: " + error;
      }
    }

    // Reads the model of a section and draws it, once.
    function start(section) {
      if (section.erd) {
        return;
      }

      const model = JSON.parse(section.querySelector(".model").textContent);
      section.erd = { model, closed: new Set(model.collapsed) };
      draw(section);
    }

    // "Expand all" and "Collapse all" of a section.
    sections.forEach((section) => {
      section.querySelectorAll("button[data-fold]").forEach((button) => {
        button.addEventListener("click", () => {
          if (!viz) {
            return;
          }

          start(section);
          const state = section.erd;
          const all = Object.keys(state.model.nodes);
          state.closed = new Set(button.dataset.fold === "closed" ? all : []);
          draw(section);
        });
      });
    });

    if (typeof Viz === "undefined") {
      sections.forEach((section) => {
        section.querySelector(".diagram").textContent =
          "The diagrams are drawn with Viz.js, which could not be loaded.";
      });
      return;
    }

    // Each diagram is drawn when it comes near the screen: `ui` alone has dozens of boxes.
    Viz.instance().then((instance) => {
      viz = instance;
      const watcher = new IntersectionObserver(
        (entries) => {
          entries.forEach((entry) => {
            if (entry.isIntersecting) {
              watcher.unobserve(entry.target);
              start(entry.target);
            }
          });
        },
        { rootMargin: "400px" },
      );

      sections.forEach((section) => watcher.observe(section));
    });
  })();
}

if (typeof module !== "undefined") {
  module.exports = { erdBuild };
}
