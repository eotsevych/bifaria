// The demo sentence in each language, and what Bifaria's offline translation made of it, unedited.
// `send` is the headline's second line, written by hand.
const SAMPLES = {
  en: {
    name: "English",
    send: "Send it in theirs.",
    said: "I'm running a little late, start without me. I'll be there in ten minutes.",
    es: "Estoy un poco atrasado, empieza sin mí. Estaré allí en diez minutos.",
    de: "Ich komme ein bisschen zu spät, fang ohne mich an. Ich bin in zehn Minuten da.",
    fr: "Je suis un peu en retard, commencez sans moi. J'arriverai dans dix minutes.",
    uk: "Я трохи запізнююся, починай без мене. Я буду там через десять хвилин.",
    pl: "Trochę się spóźniam, zacznij bez mnie. Będę tam za dziesięć minut.",
    it: "Sono un po' in ritardo, iniziate senza di me. Sarò lì tra dieci minuti.",
  },
  es: {
    name: "Spanish",
    send: "Envíalo en el suyo.",
    said: "Voy a llegar un poco tarde, empezad sin mí. Estaré ahí en diez minutos.",
    en: "I'm going to arrive a little late, start without me. I'll be there in ten minutes.",
    de: "Ich werde ein bisschen zu spät kommen, ihr könnt ohne mich anfangen. Ich bin in zehn Minuten da.",
    fr: "Je vais arriver un peu en retard, commencez sans moi. Je serai là dans dix minutes.",
    uk: "Я приїду трохи пізно, починайте без мене. Я буду там через десять хвилин.",
    pl: "Przyjadę trochę później, zaczynajcie bez mnie. Będę tam za dziesięć minut.",
    it: "Arriverò un po' in ritardo, iniziate senza di me. Sarò lì tra dieci minuti.",
  },
  de: {
    name: "German",
    send: "Sende es in ihrer.",
    said: "Ich verspäte mich ein bisschen, fangt ohne mich an. Ich bin in zehn Minuten da.",
    en: "I'm a little late, start without me. I'll be there in ten minutes.",
    es: "Llegaré un poco tarde, empieza sin mí. Estaré allí en diez minutos.",
    fr: "Je suis un peu en retard, commencez sans moi. Je serai là dans dix minutes.",
    uk: "Я трохи запізнююсь, починайте без мене. Я буду там через десять хвилин.",
    pl: "Trochę się spóźniam, zaczynajcie bez mnie. Będę za dziesięć minut.",
    it: "Sono un po' in ritardo, inizi senza di me. Sarò lì tra dieci minuti.",
  },
  fr: {
    name: "French",
    send: "Envoyez dans la leur.",
    said: "Je serai un peu en retard, commencez sans moi. J'arrive dans dix minutes.",
    en: "I'll be a little late, start without me. I'll be there in ten minutes.",
    es: "Llegaré un poco tarde, empiecen sin mí. Llego en diez minutos.",
    de: "Ich werde ein bisschen zu spät sein, beginnen Sie ohne mich. Ich komme in zehn Minuten an.",
    uk: "Я трохи запізнюся, почніть без мене. Я приїду через десять хвилин.",
    pl: "Będę trochę spóźniony, zaczynajcie bez mnie. Przyjadę za dziesięć minut.",
    it: "Sarò un po' in ritardo, iniziate senza di me. Arrivo tra dieci minuti.",
  },
  uk: {
    name: "Ukrainian",
    send: "Надсилайте їхньою.",
    said: "Я трохи затримуюсь, почніть без мене. Буду за десять хвилин.",
    en: "I'll be a little late, start without me. I'll be there in ten minutes.",
    es: "Me estoy retrasando un poco, empiecen sin mí. Estaré en diez minutos.",
    de: "Ich bin ein wenig verspätet, fangen Sie ohne mich an. Ich bin in zehn Minuten da.",
    fr: "Je suis un peu en retard, commencez sans moi. J'arriverai dans dix minutes.",
    pl: "Trochę się opóźniam, zacznij bez mnie. Będę za dziesięć minut.",
    it: "Sono un po' in ritardo, iniziate senza di me. Sarò tra dieci minuti.",
  },
  pl: {
    name: "Polish",
    send: "Wyślij w ich języku.",
    said: "Trochę się spóźnię, zacznijcie beze mnie. Będę za dziesięć minut.",
    en: "I'll be a little late, start without me. I'll be there in ten minutes.",
    es: "Me retrasaré un poco, empiecen sin mí. Estaré en diez minutos.",
    de: "Ich werde ein bisschen zu spät kommen, ihr könnt ohne mich anfangen. Ich bin in zehn Minuten da.",
    fr: "Je serai un peu en retard, commencez sans moi. J'arriverai dans dix minutes.",
    uk: "Я трохи запізнюся, почніть без мене. Я буду через десять хвилин.",
    it: "Arriverò un po' in ritardo, iniziate senza di me. Sarò tra dieci minuti.",
  },
  it: {
    name: "Italian",
    send: "Invia nella loro.",
    said: "Farò un po' tardi, iniziate senza di me. Arrivo tra dieci minuti.",
    en: "I'll be a little late, start without me. I'll arrive in ten minutes.",
    es: "Llegaré un poco tarde, empiecen sin mí. Llego en diez minutos.",
    de: "Ich werde etwas spät kommen, ihr fangt ohne mich an. Ich komme in zehn Minuten an.",
    fr: "Je serai un peu en retard, commencez sans moi. J'arrive dans dix minutes.",
    uk: "Я прийду трохи пізно, починайте без мене. Приїду через десять хвилин.",
    pl: "Przyjadę trochę później, zaczynajcie bez mnie. Przyjadę za dziesięć minut.",
  },
};

const $ = (id) => document.getElementById(id);
const pill = $("pill");
const pipe = $("pipe");
const typed = $("typed");
const from = $("from");
const to = $("to");
const stops = pipe.querySelectorAll("li");
const keys = document.querySelectorAll("button.key");
const theirs = $("theirs");
const reduceMotion = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
const pageLang = document.documentElement.lang;

let mode = "translate";
let timer;
let headlineTimer;

// The app's own stages, colors and wording. `stop` is the matching stop on the line.
function stages() {
  const source = SAMPLES[from.value];
  const target = SAMPLES[to.value].name;
  return mode === "translate"
    ? [
        {
          stop: 0,
          state: "listen",
          c: "#ff8a4c",
          title: "Listening",
          sub: `Translating to ${target}`,
        },
        { stop: 1, state: "work", c: "#00d4ff", title: "Transcribing", sub: "On this device" },
        {
          stop: 2,
          state: "work",
          c: "#e58bdb",
          title: "Translating",
          sub: `${source.name} → ${target}`,
        },
        { stop: 3, state: "done", c: "#00e5a0", title: "Pasted", sub: "Translated offline" },
      ]
    : [
        { stop: 0, state: "listen", c: "#7c6fff", title: "Listening", sub: `In ${source.name}` },
        { stop: 1, state: "work", c: "#00d4ff", title: "Transcribing", sub: "On this device" },
        { stop: 3, state: "done", c: "#00e5a0", title: "Pasted", sub: "Natural speech" },
      ];
}

// The colored line has reached this stop; past the last one it runs off the page.
function fillTo(stop) {
  const box = pipe.getBoundingClientRect();
  const li = stop && stop.getBoundingClientRect();
  pipe.style.setProperty("--right", li ? `${box.right - li.left}px` : "-20px");
  pipe.style.setProperty("--bottom", li ? `${box.bottom - li.top}px` : "-20px");
}

// The headline's second line, in the language the demo is translating into.
function translateHeadline(on) {
  clearTimeout(headlineTimer);
  if (on) {
    theirs.textContent = SAMPLES[to.value].send;
    theirs.lang = to.value;
    headlineTimer = setTimeout(translateHeadline, 5000, false);
  }
  theirs.parentElement.classList.toggle("on", on);
}

function show(i) {
  const s = stages()[i];
  const done = s.state === "done";
  pill.dataset.state = s.state;
  pipe.dataset.mode = mode;
  for (const el of [pill, pipe]) el.style.setProperty("--c", s.c);
  $("pill-title").textContent = s.title;
  $("pill-sub").textContent = s.sub;
  stops.forEach((li, n) => {
    li.classList.toggle("on", n === s.stop);
    li.classList.toggle("ahead", n > s.stop);
  });
  fillTo(done ? null : stops[s.stop]);
  if (s.title === "Translating" && to.value !== pageLang) translateHeadline(true);
  typed.lang = mode === "translate" ? to.value : from.value;
  typed.textContent = done ? $(mode === "translate" ? "translated" : "said").textContent : "";
  for (const key of keys)
    key.classList.toggle("down", s.state === "listen" && key.dataset.mode === mode);
  if (!done) timer = setTimeout(() => show(i + 1), s.state === "listen" ? 1900 : 1000);
}

function run(newMode) {
  mode = newMode;
  clearTimeout(timer);
  translateHeadline(false);
  // Start again from the key: empty the line at once, then let it fill.
  pipe.classList.add("empty");
  pipe.dataset.mode = mode;
  void pipe.offsetWidth;
  pipe.classList.remove("empty");
  show(reduceMotion ? stages().length - 1 : 0);
}

function setLangs(a, b) {
  from.value = a;
  to.value = b;
  $("said").textContent = SAMPLES[a].said;
  $("said").lang = a;
  $("translated").textContent = SAMPLES[a][b];
  $("translated").lang = b;
}

const languageNames = new Intl.DisplayNames([pageLang], { type: "language" });
for (const select of [from, to])
  select.replaceChildren(
    ...Object.keys(SAMPLES).map((code) => {
      const name = languageNames.of(code);
      return new Option(name[0].toUpperCase() + name.slice(1), code);
    }),
  );
// Start from the visitor's own language: English speakers send Spanish, everyone else English.
const mine = navigator.language.slice(0, 2);
const speaks = SAMPLES[mine] && mine !== "en" ? mine : pageLang;
let pair = speaks === "en" ? ["en", "es"] : [speaks, "en"];
setLangs(...pair);
run(mode);

// Announce results only once the visitor starts using the demo, not on page load.
const announce = () => typed.setAttribute("aria-live", "polite");
for (const select of [from, to])
  select.addEventListener("change", () => {
    announce();
    // Picking the language that's already on the other side swaps the two.
    pair = from.value === to.value ? [pair[1], pair[0]] : [from.value, to.value];
    setLangs(...pair);
    run("translate");
  });
for (const key of keys)
  key.addEventListener("click", () => {
    announce();
    run(key.dataset.mode);
  });
// The same keys the Mac app listens to.
window.addEventListener("keydown", (e) => {
  if (e.repeat) return;
  if (e.code === "AltRight") run("dictate");
  if (e.code === "ControlRight") run("translate");
});

// The recording in the Audio Lab example.
for (let i = 0; i < 72; i++) {
  const bar = document.createElement("i");
  bar.style.height = `${18 + 82 * Math.abs(Math.sin(i * 0.9) * Math.cos(i * 0.23))}%`;
  $("wave").append(bar);
}

// Offer the page in the visitor's language, if there is one.
const ownPage = document.querySelector(`#langs a[lang="${mine}"]`);
if (ownPage && mine !== pageLang) {
  const hint = ownPage.cloneNode(true);
  hint.className = "lang-hint";
  document.querySelector(".lang").before(hint);
}

// Point the first button at the visitor's own device. An iPad says it's a Mac, but Macs have no touch.
const ua = navigator.userAgent;
const iOS = /iPhone|iPad/.test(ua) || (/Mac/.test(ua) && navigator.maxTouchPoints > 1);
const os = iOS
  ? null
  : /Mac/.test(ua)
    ? "Mac"
    : /Windows/.test(ua)
      ? "Windows"
      : /Linux/.test(ua) && !/Android/.test(ua)
        ? "Linux"
        : null;
const computer = $("hero-computer");
if (iOS) {
  computer.classList.add("btn-line");
  $("hero-iphone").classList.remove("btn-line");
  computer.before($("hero-iphone"));
}
if (os) {
  const system = $("systems").querySelector(`[data-os="${os}"]`);
  $("systems").prepend(system);
  system.classList.add("yours");
  computer.textContent = computer.dataset.os.replace("{os}", os);
  // Linux has three packages to choose from, so its button leads to the list.
  if (os !== "Linux") {
    computer.href = system.querySelector("a").href;
    // The download starts, and the page shows what to do with it.
    if (os === "Mac") computer.addEventListener("click", () => $("start").scrollIntoView());
  }
}
