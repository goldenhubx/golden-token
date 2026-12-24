(() => {
  const root = document.documentElement;
  const themeToggle = document.querySelector("[data-theme-toggle]");
  const themeLabel = document.querySelector("[data-theme-label]");

  const syncTheme = () => {
    if (!themeToggle || !themeLabel) return;
    const dark = root.getAttribute("data-theme") === "dark";
    themeToggle.setAttribute("aria-pressed", String(dark));
    themeLabel.textContent = dark ? "Activer le mode clair" : "Activer le mode sombre";
  };

  const setCommentsTheme = (theme) => {
    const frame = document.querySelector("iframe.utterances");
    if (!frame) return;
    frame.contentWindow.postMessage({
      type: "set-theme",
      theme: theme === "dark" ? "github-dark" : "github-light"
    }, "https://utteranc.es");
  };

  syncTheme();

  if (themeToggle) {
    themeToggle.addEventListener("click", () => {
      const theme = root.getAttribute("data-theme") === "dark" ? "light" : "dark";
      root.setAttribute("data-theme", theme);
      try {
        localStorage.setItem("golden-token-theme", theme);
      } catch (error) {
        syncTheme();
      }
      syncTheme();
      setCommentsTheme(theme);
    });
  }

  const comments = document.querySelector("[data-utterances]");
  if (comments) {
    const script = document.createElement("script");
    script.src = "https://utteranc.es/client.js";
    script.async = true;
    script.crossOrigin = "anonymous";
    script.setAttribute("repo", comments.dataset.repo);
    script.setAttribute("issue-term", "pathname");
    script.setAttribute("label", "comments");
    script.setAttribute("theme", root.getAttribute("data-theme") === "dark" ? "github-dark" : "github-light");
    comments.appendChild(script);
  }

  const panel = document.querySelector("[data-search-panel]");
  const list = document.querySelector("[data-article-list]");
  if (!panel || !list) return;

  const input = panel.querySelector("[data-search-input]");
  const status = panel.querySelector("[data-search-status]");
  const buttons = Array.from(panel.querySelectorAll("[data-category]"));
  const initialHTML = list.innerHTML;
  let articles = [];
  let loading = null;
  let activeCategory = "all";
  let requestId = 0;
  let timer;

  const normalize = (value) => String(value || "")
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "")
    .toLowerCase();

  const escapeHtml = (value) => String(value || "").replace(/[&<>"']/g, (character) => ({
    "&": "&amp;",
    "<": "&lt;",
    ">": "&gt;",
    "\"": "&quot;",
    "'": "&#039;"
  })[character]);

  const formatDate = (value) => new Intl.DateTimeFormat("fr-FR", {
    day: "numeric",
    month: "long",
    year: "numeric"
  }).format(new Date(`${value}T12:00:00`));

  const cardTemplate = (item) => {
    const categories = (item.categories || []).map((category) => `<li><span>${escapeHtml(category)}</span></li>`).join("");
    const image = item.image ? `<a class="card-image" href="${escapeHtml(item.url)}" tabindex="-1" aria-hidden="true"><img src="${escapeHtml(item.image)}" alt="" width="1600" height="900" loading="lazy" decoding="async"></a>` : "";
    return `<article class="article-card">${image}<div class="card-body"><div class="card-meta"><ul class="category-list" aria-label="Catégories">${categories}</ul><time datetime="${escapeHtml(item.date)}">${formatDate(item.date)}</time></div><h3 class="card-title"><a href="${escapeHtml(item.url)}">${escapeHtml(item.title)}</a></h3><p>${escapeHtml(item.description)}</p><a class="text-link" href="${escapeHtml(item.url)}" aria-label="Lire ${escapeHtml(item.title)}">Lire l’article <span aria-hidden="true">→</span></a></div></article>`;
  };

  const loadArticles = () => {
    if (!loading) {
      loading = fetch(panel.dataset.searchIndex)
        .then((response) => {
          if (!response.ok) throw new Error("Search index unavailable");
          return response.json();
        })
        .then((data) => {
          articles = data.articles || [];
          return articles;
        })
        .catch((error) => {
          loading = null;
          status.textContent = "La recherche est momentanément indisponible.";
          throw error;
        });
    }
    return loading;
  };

  const render = async () => {
    const query = normalize(input.value.trim());
    const currentRequest = ++requestId;
    if (!query && activeCategory === "all") {
      list.innerHTML = initialHTML;
      status.textContent = "";
      return;
    }
    try {
      await loadArticles();
    } catch (error) {
      return;
    }
    if (currentRequest !== requestId) return;
    const matches = articles.filter((item) => {
      const categories = item.categories || [];
      const categoryMatch = activeCategory === "all" || categories.some((category) => normalize(category) === normalize(activeCategory));
      const content = normalize([item.title, item.description, item.content, categories.join(" ")].join(" "));
      return categoryMatch && (!query || content.includes(query));
    });
    const plural = matches.length > 1 ? "s" : "";
    status.textContent = `${matches.length} article${plural} trouvé${plural}`;
    list.innerHTML = matches.length ? matches.map(cardTemplate).join("") : '<p class="empty-state">Aucun article ne correspond à votre recherche.</p>';
  };

  input.addEventListener("input", () => {
    window.clearTimeout(timer);
    timer = window.setTimeout(render, 120);
  });

  buttons.forEach((button) => {
    button.addEventListener("click", () => {
      activeCategory = button.dataset.category;
      buttons.forEach((item) => item.setAttribute("aria-pressed", String(item === button)));
      render();
    });
  });
})();
