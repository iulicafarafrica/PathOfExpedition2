// Afiseaza descarcarile reale ale asset-urilor din GitHub Releases (download_count oferit de GitHub).
// Nu necesita modificari in aplicatie si nu colecteaza date de la utilizatori.
// Folosire: node tools/release-stats.js [--json]
// Optional: env GITHUB_TOKEN (pentru limita mai mare de API; fara token merge oricum).
"use strict";
const https = require("https");

const REPO = process.env.XPC_REPO || "iulicafarafrica/PathOfExpedition2";

function get(url) {
  return new Promise((resolve, reject) => {
    https.get(url, { headers: { "User-Agent": "poe-release-stats", Accept: "application/vnd.github+json", ...(process.env.GITHUB_TOKEN ? { Authorization: "Bearer " + process.env.GITHUB_TOKEN } : {}) } }, (res) => {
      let d = "";
      res.on("data", (c) => (d += c));
      res.on("end", () => {
        if (res.statusCode !== 200) return reject(new Error("HTTP " + res.statusCode + " " + d.slice(0, 200)));
        try { resolve(JSON.parse(d)); } catch (e) { reject(e); }
      });
    }).on("error", reject);
  });
}

(async () => {
  const releases = await get(`https://api.github.com/repos/${REPO}/releases?per_page=100`);
  const out = [];
  let grand = 0;
  for (const rel of releases) {
    for (const a of rel.assets || []) {
      out.push({ tag: rel.tag_name, name: a.name, downloads: a.download_count || 0, size: a.size, published: rel.published_at });
      grand += a.download_count || 0;
    }
  }
  if (process.argv.includes("--json")) {
    console.log(JSON.stringify({ repo: REPO, totalDownloads: grand, assets: out }, null, 2));
    return;
  }
  console.log("Repo:", REPO);
  console.log("");
  for (const rel of releases) {
    const assets = (rel.assets || []).filter((a) => !a.name.toLowerCase().endsWith(".sig"));
    if (!assets.length) continue;
    const total = assets.reduce((s, a) => s + (a.download_count || 0), 0);
    console.log(`${rel.tag_name}  (${(rel.published_at || "").slice(0, 10)})  -  ${total} descarcari`);
    for (const a of assets) console.log(`   ${String(a.download_count || 0).padStart(7)}  ${a.name}`);
  }
  console.log("");
  console.log("TOTAL descarcari asset-uri:", grand);
  console.log("Nota: GitHub numara descarcarile (inclusiv re-descarcari/boti), nu utilizatori unici.");
})().catch((e) => { console.error("Eroare:", e.message); process.exit(1); });
