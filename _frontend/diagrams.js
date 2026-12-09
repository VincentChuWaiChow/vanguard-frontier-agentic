// Lazily loaded by app.js only on pages that contain ```mermaid blocks.
// securityLevel "strict" (Mermaid's default, set explicitly): label HTML is
// encoded and click handlers are disabled.
import mermaid from "mermaid";

const palette = (dark) => ({
  darkMode: dark,
  background: "transparent",
  fontFamily: "Inter Variable, ui-sans-serif, system-ui, sans-serif",
  fontSize: "14px",
  primaryColor: dark ? "#0e1a2b" : "#ecfeff",
  primaryTextColor: dark ? "#e6edf7" : "#0b1220",
  primaryBorderColor: dark ? "#22d3ee" : "#0891b2",
  secondaryColor: dark ? "#1a1433" : "#f5f3ff",
  tertiaryColor: dark ? "#0b1020" : "#f8fafc",
  lineColor: dark ? "#6b7891" : "#94a3b8",
  clusterBkg: dark ? "#0b1020" : "#f8fafc",
  clusterBorder: dark ? "#2a3650" : "#cbd5e1",
  edgeLabelBackground: dark ? "#05070d" : "#ffffff",
  noteBkgColor: dark ? "#1a1433" : "#f5f3ff",
  noteTextColor: dark ? "#e6edf7" : "#0b1220",
});

let seq = 0;

export async function renderDiagrams(blocks) {
  const figures = blocks.map((block) => {
    const source = (block.matches("pre") ? block : block.querySelector("pre"))?.textContent ?? "";
    const figure = document.createElement("figure");
    figure.className = "mermaid-figure";
    figure.dataset.source = source;
    const canvas = document.createElement("div");
    canvas.className = "mermaid-canvas";
    const details = document.createElement("details");
    const summary = document.createElement("summary");
    summary.textContent = "Diagram source";
    details.append(summary, block.cloneNode(true));
    figure.append(canvas, details);
    block.replaceWith(figure);
    return figure;
  });

  const draw = async () => {
    const dark = document.documentElement.getAttribute("data-theme") === "dark";
    mermaid.initialize({ startOnLoad: false, securityLevel: "strict", theme: "base", themeVariables: palette(dark) });
    for (const fig of figures) {
      const canvas = fig.querySelector(".mermaid-canvas");
      try {
        const { svg } = await mermaid.render(`vfa-mermaid-${seq++}`, fig.dataset.source);
        canvas.innerHTML = svg;
        fig.querySelector("details").open = false;
      } catch {
        canvas.replaceChildren();
        fig.querySelector("details").open = true; // fall back to the readable source
      }
    }
  };

  await draw();
  new MutationObserver(draw).observe(document.documentElement, { attributes: true, attributeFilter: ["data-theme"] });
}
