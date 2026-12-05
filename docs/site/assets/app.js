// Barracuda site — small progressive enhancements. No dependencies.
(() => {
  "use strict";

  // mobile nav
  const toggle = document.querySelector(".nav__toggle");
  const links = document.querySelector(".nav__links");
  if (toggle && links) {
    toggle.addEventListener("click", () => {
      const open = links.classList.toggle("is-open");
      toggle.classList.toggle("open", open);
      toggle.setAttribute("aria-expanded", String(open));
    });
    links.addEventListener("click", (e) => {
      if (e.target.closest("a")) {
        links.classList.remove("is-open");
        toggle.classList.remove("open");
        toggle.setAttribute("aria-expanded", "false");
      }
    });
  }

  // copy buttons
  document.querySelectorAll(".copy").forEach((btn) => {
    if (!btn.getAttribute("aria-label")) {
      btn.setAttribute("aria-label", "Copy code to clipboard");
    }
    btn.addEventListener("click", async () => {
      const el = document.getElementById(btn.dataset.copy);
      if (!el) return;
      const text = el.innerText;
      try {
        await navigator.clipboard.writeText(text);
      } catch {
        const ta = document.createElement("textarea");
        ta.value = text;
        document.body.appendChild(ta);
        ta.select();
        document.execCommand("copy");
        ta.remove();
      }
      const prev = btn.textContent;
      btn.textContent = "Copied";
      btn.dataset.copied = "true";
      setTimeout(() => {
        btn.textContent = prev;
        btn.dataset.copied = "false";
      }, 1200);
    });
  });

  // tabs
  document.querySelectorAll(".tabs").forEach((group) => {
    const tabs = group.querySelectorAll(".tab");
    const panels = group.parentElement.querySelectorAll(".tab-panel");
    if (!group.id) group.id = "tabs";
    tabs.forEach((tab, i) => {
      const panel = document.getElementById(tab.dataset.tab);
      tab.id = `${group.id}-tab-${i}`;
      if (panel) {
        panel.setAttribute("role", "tabpanel");
        tab.setAttribute("aria-controls", panel.id);
        panel.setAttribute("aria-labelledby", tab.id);
      }
      tab.addEventListener("click", () => {
        if (tab.getAttribute("aria-selected") === "true") return;
        const panel = document.getElementById(tab.dataset.tab);
        const current = group.parentElement.querySelector(".tab-panel.is-active");
        if (current) {
          current.style.opacity = "0";
          current.style.transform = "translateY(6px)";
        }
        setTimeout(() => {
          tabs.forEach((t) => t.setAttribute("aria-selected", "false"));
          tab.setAttribute("aria-selected", "true");
          panels.forEach((p) => p.classList.remove("is-active"));
          if (panel) {
            panel.classList.add("is-active");
            panel.style.opacity = "1";
            panel.style.transform = "translateY(0)";
          }
        }, current ? 220 : 0);
      });
    });
  });

  // event filter
  const input = document.querySelector("[data-filter]");
  if (input) {
    const rows = Array.from(document.querySelectorAll("[data-event-row]"));
    // stagger the first rows in
    if (!window.matchMedia("(prefers-reduced-motion: reduce)").matches) {
      rows.slice(0, 40).forEach((row, i) => {
        row.style.setProperty("--i", String(i));
        row.classList.add("row-in");
      });
    }
    const count = document.querySelector("[data-count-label]");
    const apply = () => {
      const q = input.value.trim().toLowerCase();
      let shown = 0;
      rows.forEach((row) => {
        const match = q === "" || row.dataset.event.toLowerCase().includes(q);
        row.style.display = match ? "" : "none";
        if (match) shown += 1;
      });
      if (count) count.textContent = `${shown} / ${rows.length} events`;
    };
    input.addEventListener("input", apply);
    apply();
  }

  // ---- tiny syntax highlighter (no dependencies) ----
  const KEYWORDS = {
    lua: new Set(["and", "break", "do", "else", "elseif", "end", "false", "for", "function", "goto", "if", "in", "local", "nil", "not", "or", "repeat", "return", "then", "true", "until", "while", "require"]),
    toml: new Set(["true", "false"]),
    bash: new Set(["mise", "just", "cargo", "uv", "cd", "npm", "cmake", "ctest", "pytest", "git", "export", "sudo", "apt", "docker"]),
    js: new Set(["const", "let", "var", "function", "return", "if", "else", "for", "while", "new", "class", "import", "export", "from", "async", "await", "true", "false", "null", "undefined", "this"]),
  };
  const PATTERNS = {
    lua: /--\[\[[\s\S]*?\]\]|--[^\n]*|"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*'|\b\d+(?:\.\d+)?\b|\b[A-Za-z_]\w*\b/g,
    toml: /#[^\n]*|\[\[?[^\]\n]+\]?\]|"(?:\\.|[^"\\])*"|'[^']*'|\b\d+(?:\.\d+)?\b|\b[A-Za-z_][\w-]*\b/g,
    bash: /#[^\n]*|"(?:\\.|[^"\\])*"|'[^']*'|\b\d+\b|--?[A-Za-z][\w-]*|\b[A-Za-z_]\w*\b/g,
    js: /\/\/[^\n]*|\/\*[\s\S]*?\*\/|"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*'|`(?:\\.|[^`\\])*`|\b\d+(?:\.\d+)?\b|\b[A-Za-z_]\w*\b/g,
  };

  const esc = (s) =>
    s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");

  function classify(token, lang) {
    const c = token[0];
    if (lang === "lua" && c === "-") return "tok-comment";
    if (lang === "toml" && c === "#") return "tok-comment";
    if (lang === "bash" && c === "#") return "tok-comment";
    if (lang === "js" && (c === "/" || token.startsWith("/*"))) return "tok-comment";
    if (c === '"' || c === "'" || c === "`") return "tok-string";
    if (lang === "toml" && c === "[") return "tok-section";
    if (lang === "bash" && c === "-") return "tok-flag";
    if (/^\d/.test(token)) return "tok-number";
    if (KEYWORDS[lang] && KEYWORDS[lang].has(token)) return "tok-keyword";
    return null;
  }

  function langFor(code) {
    const explicit = code.className.match(/language-(\w+)/);
    if (explicit) return explicit[1];
    const head =
      (code.closest(".code") &&
        code.closest(".code").querySelector(".code__head span")) ||
      code.parentElement.querySelector(".code__head span");
    const name = (head && head.textContent) || "";
    if (/\.luamc|\blua\b/.test(name)) return "lua";
    if (/\.toml/.test(name)) return "toml";
    if (/terminal|\.sh|\bbash\b/.test(name)) return "bash";
    if (/\.m?js|\bts\b/.test(name)) return "js";
    return "plain";
  }

  function highlight(text, lang) {
    const re = PATTERNS[lang];
    if (!re) return esc(text);
    let out = "";
    let last = 0;
    let m;
    re.lastIndex = 0;
    while ((m = re.exec(text)) !== null) {
      out += esc(text.slice(last, m.index));
      const cls = classify(m[0], lang);
      out += cls
        ? `<span class="${cls}">${esc(m[0])}</span>`
        : esc(m[0]);
      last = m.index + m[0].length;
      if (m[0].length === 0) re.lastIndex += 1;
    }
    out += esc(text.slice(last));
    return out;
  }

  document.querySelectorAll("pre > code").forEach((code) => {
    if (code.dataset.highlighted === "true") return;
    const lang = langFor(code);
    const text = code.textContent;
    code.innerHTML = highlight(text, lang);
    code.dataset.highlighted = "true";
  });

  // ---- gentle scroll reveal (respects reduced motion) ----
  const reduce = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  if (!reduce && "IntersectionObserver" in window) {
    const targets = Array.from(
      document.querySelectorAll(".hero > *, main .section")
    ).filter((el) => !el.querySelector("[data-filter]"));
    targets.forEach((el, i) => {
      el.classList.add("reveal");
      el.style.setProperty("--d", `${(i % 5) * 70}ms`);
    });
    const io = new IntersectionObserver(
      (entries) => {
        entries.forEach((entry) => {
          if (entry.isIntersecting) {
            entry.target.classList.add("is-visible");
            io.unobserve(entry.target);
          }
        });
      },
      { rootMargin: "0px 0px -8% 0px", threshold: 0.06 }
    );
    targets.forEach((el) => io.observe(el));
  }

  // ---- count-up stats ----
  const counters = document.querySelectorAll("[data-count]");
  if (!reduce && counters.length && "IntersectionObserver" in window) {
    const cio = new IntersectionObserver(
      (entries) => {
        entries.forEach((entry) => {
          if (!entry.isIntersecting) return;
          const el = entry.target;
          const target = Number.parseFloat(el.dataset.count || "0");
          const start = performance.now();
          const dur = 900;
          const step = (now) => {
            const t = Math.min(1, (now - start) / dur);
            const eased = 1 - Math.pow(1 - t, 3);
            el.textContent = String(Math.round(target * eased));
            if (t < 1) requestAnimationFrame(step);
            else el.textContent = String(target);
          };
          requestAnimationFrame(step);
          cio.unobserve(el);
        });
      },
      { threshold: 0.5 }
    );
    counters.forEach((el) => cio.observe(el));
  }

  // ---- scroll progress bar ----
  if (!reduce) {
    const bar = document.createElement("div");
    bar.className = "progress";
    document.body.appendChild(bar);
    const update = () => {
      const root = document.documentElement;
      const max = root.scrollHeight - root.clientHeight;
      const pct = max > 0 ? (root.scrollTop / max) * 100 : 0;
      bar.style.width = `${pct}%`;
    };
    document.addEventListener("scroll", update, { passive: true });
    window.addEventListener("resize", update);
    update();
  }
  // ---- spotlight + tilt on feature cards ----
  if (!reduce && window.matchMedia("(pointer: fine)").matches) {
    document.querySelectorAll(".feature").forEach((card) => {
      card.addEventListener("mousemove", (e) => {
        const r = card.getBoundingClientRect();
        card.style.setProperty("--mx", `${e.clientX - r.left}px`);
        card.style.setProperty("--my", `${e.clientY - r.top}px`);
        const rx = ((e.clientY - r.top) / r.height - 0.5) * -4;
        const ry = ((e.clientX - r.left) / r.width - 0.5) * 4;
        card.style.transform = `perspective(900px) rotateX(${rx}deg) rotateY(${ry}deg) translateY(-4px)`;
      });
      card.addEventListener("mouseleave", () => {
        card.style.transform = "";
      });
    });

    // magnetic buttons
    document.querySelectorAll(".btn").forEach((btn) => {
      btn.addEventListener("mousemove", (e) => {
        const r = btn.getBoundingClientRect();
        const mx = e.clientX - r.left - r.width / 2;
        const my = e.clientY - r.top - r.height / 2;
        btn.style.transform = `translate(${mx * 0.12}px, ${my * 0.12}px)`;
      });
      btn.addEventListener("mouseleave", () => {
        btn.style.transform = "";
      });
    });
  }
})();