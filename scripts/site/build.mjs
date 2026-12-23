// Builds bifaria.com: site/ as it is, plus one home page per language in translations.json.
// Preview: node scripts/site/build.mjs && python3 -m http.server 8000 -d site-dist
//
// translations.json is keyed by the English text as it stands in site/index.html (a whole element
// or the text up to the next tag). Change a line there and its old translations no longer match:
// the build warns, and that line stays English until translations.json has the new one.
import { cpSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";

const OUT = "site-dist";
const HOME = "https://bifaria.com/";
const { RELEASE = "", GITHUB_SHA = "dev" } = process.env;

const { _languages: languages, ...texts } = JSON.parse(
  readFileSync("scripts/site/translations.json", "utf8"),
);
const english = readFileSync("site/index.html", "utf8");
const urlOf = (lang) => (lang === "en" ? HOME : `${HOME}${lang}/`);

const escape = (s) => s.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
/** Replaces `text` where it fills a tag's content, or an attribute, up to the next tag. */
function translate(html, text, translation) {
  let found = false;
  const out = html.replace(
    new RegExp(`([>"])(\\s*)${escape(text)}(?=\\s*[<"])`, "g"),
    (_, before, space) => {
      found = true;
      return before + (/^[.,]/.test(translation) ? "" : space) + translation;
    },
  );
  return { out, found };
}

/** What every page gets: the released version in download links, and file names that beat caches. */
function finish(html) {
  if (/^v\d+\.\d+\.\d+$/.test(RELEASE))
    html = html.replace(
      /\/v\d+\.\d+\.\d+\/Bifaria([_-])\d+\.\d+\.\d+/g,
      `/${RELEASE}/Bifaria$1${RELEASE.slice(1)}`,
    );
  return html.replaceAll("?v=dev", `?v=${GITHUB_SHA.slice(0, 7)}`);
}

function homePage(lang) {
  let html = english;
  if (lang !== "en") {
    const column = languages.indexOf(lang);
    for (const [text, translations] of Object.entries(texts)) {
      const { out, found } = translate(html, text, translations[column]);
      if (!found && column === 0)
        console.warn(`::warning file=scripts/site/translations.json::Not on the page: ${text}`);
      html = out;
    }
    const own = html.match(new RegExp(`lang="${lang}">([^<]+)</a>`))[1];
    html = html
      .replace('<html lang="en">', `<html lang="${lang}">`)
      .replace(`rel="canonical" href="${HOME}"`, `rel="canonical" href="${urlOf(lang)}"`)
      .replace(`og:url" content="${HOME}"`, `og:url" content="${urlOf(lang)}"`)
      .replace("/assets/og.png", `/assets/og-${lang}.png`)
      .replace('aria-label="Language: English">EN<', `aria-label="${own}">${lang.toUpperCase()}<`);
  }
  const alternates = ["en", ...languages]
    .map((l) => `<link rel="alternate" hreflang="${l}" href="${urlOf(l)}">`)
    .concat(`<link rel="alternate" hreflang="x-default" href="${HOME}">`);
  return html
    .replace('<link rel="canonical"', `${alternates.join("\n")}\n<link rel="canonical"`)
    .replace(
      `hreflang="${lang}" lang="${lang}">`,
      `hreflang="${lang}" lang="${lang}" aria-current="page">`,
    );
}

rmSync(OUT, { recursive: true, force: true });
cpSync("site", OUT, { recursive: true });
for (const file of readdirSync(OUT).filter((f) => f.endsWith(".html") && f !== "index.html"))
  writeFileSync(`${OUT}/${file}`, finish(readFileSync(`${OUT}/${file}`, "utf8")));
for (const lang of ["en", ...languages]) {
  const dir = lang === "en" ? OUT : `${OUT}/${lang}`;
  mkdirSync(dir, { recursive: true });
  writeFileSync(`${dir}/index.html`, finish(homePage(lang)));
}
const pages = [...["en", ...languages].map(urlOf), `${HOME}support.html`, `${HOME}privacy.html`];
writeFileSync(
  `${OUT}/sitemap.xml`,
  `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n${pages.map((p) => `  <url><loc>${p}</loc></url>`).join("\n")}\n</urlset>\n`,
);
