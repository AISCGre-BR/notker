const root = document.documentElement;
const header = document.querySelector("header");
const menu = document.querySelector("#menu");
const resources = menu.querySelector(".resources");
const toggle = document.querySelector(".toggle");
const links = [...menu.querySelectorAll("a"), header.querySelector(".nav-download")];
const story = document.querySelector(".story");
const hero = document.querySelector(".hero");
const audience = document.querySelector(".audience");
const front = document.querySelector(".front .zoom");
const photo = front.querySelector(".heritage-preview");
const caption = front.querySelector(".caption");
const back = document.querySelector(".verso");
const decoration = document.querySelector(".decoration");
const sections = [...document.querySelectorAll(".hero, .audience, .feature, main > section")];
const motion = matchMedia("(prefers-reduced-motion: no-preference)");
const wide = matchMedia("(min-width: 961px) and (min-height: 620px)");

function setMenu(open) {
  menu.classList.toggle("open", open);
  toggle.setAttribute("aria-expanded", String(open));
  if (!open) resources.open = false;
}

toggle.hidden = false;
toggle.addEventListener("click", () => setMenu(!menu.classList.contains("open")));
document.addEventListener("click", event => {
  if (toggle.contains(event.target)) return;
  if (!menu.contains(event.target) || event.target.closest("a")) setMenu(false);
  else if (!resources.contains(event.target)) resources.open = false;
});
document.addEventListener("focusin", event => {
  if (!menu.contains(event.target) && !toggle.contains(event.target)) setMenu(false);
  else if (!resources.contains(event.target)) resources.open = false;
});
document.addEventListener("keydown", event => {
  if (event.key !== "Escape") return;
  if (resources.open) {
    resources.open = false;
    resources.querySelector("summary").focus();
  } else if (menu.classList.contains("open")) {
    setMenu(false);
    toggle.focus();
  }
});
root.classList.add("enhanced");

const viewer = document.querySelector("dialog");
for (const link of document.querySelectorAll(".zoom")) {
  link.addEventListener("click", event => {
    if (!viewer.showModal || event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) return;
    event.preventDefault();
    const source = link.querySelector("img");
    const image = viewer.querySelector("img");
    image.alt = source?.alt || link.textContent.trim();
    image.src = link.href;
    viewer.showModal();
  });
}
viewer.addEventListener("click", event => {
  if (event.target === viewer) viewer.close();
});

const clamp = value => Math.max(0, Math.min(1, value));
let frame;
let playing;

function layout() {
  playing = motion.matches && wide.matches;
  root.classList.toggle("playing", playing);
  // Extra-large text needs to scroll naturally, with room for all the links.
  if (playing && story.offsetHeight > decoration.offsetHeight * 2 + 2) {
    playing = false;
    root.classList.remove("playing");
  }
  for (const part of [front, photo, caption, back, hero]) part.removeAttribute("style");
  decoration.style.removeProperty("--progress");
  paint();
}

// Turn like a page around the vertical axis, keeping both faces upright.
// Switch faces edge-on, when the front and reverse have the same outline.
function turn(progress, remaining) {
  const t = progress * progress * (3 - 2 * progress);
  const onFront = t < .5;
  const angle = 180 * (onFront ? t : t - 1);
  const face = onFront ? photo : back;
  const frontBox = front.getBoundingClientRect();
  const width = photo.offsetWidth * (1 - t) + back.offsetWidth * t;
  const height = photo.offsetHeight * (1 - t) + back.offsetHeight * t;
  const center = frontBox.left + frontBox.width / 2;
  const x = (root.clientWidth / 2 - center) * (onFront ? t : t - 1);
  const inset = (frontBox.height - photo.offsetHeight) / 2;
  const y = onFront ? t * inset : -remaining - (1 - t) * inset;
  const sx = width / face.offsetWidth;
  const sy = height / face.offsetHeight;
  front.style.opacity = onFront ? 1 : 0;
  front.style.pointerEvents = onFront ? "auto" : "none";
  hero.style.pointerEvents = t < .4 ? "auto" : "none";
  caption.style.opacity = clamp(1 - t * 5);
  hero.style.opacity = clamp(1 - t * 2.5);
  back.style.opacity = onFront ? 0 : 1;
  back.style.pointerEvents = onFront ? "none" : "auto";
  face.style.transform = t === 0 || t === 1 ? "none" :
    "translate(" + x + "px," + y + "px) perspective(" + width * 5 + "px) rotateY(" + angle + "deg) scale(" + sx + "," + sy + ")";
}

function paint() {
  frame = undefined;
  const top = header.offsetHeight;
  const middle = (innerHeight + top) / 2;
  const section = sections.find(item => {
    const bounds = item.getBoundingClientRect();
    return bounds.top <= middle && bounds.bottom > middle;
  });
  const atEnd = scrollY + innerHeight >= root.scrollHeight - 2;
  const active = "#" + (section?.id || "");
  const selected = atEnd && location.hash === "#licenca" ? "#licenca" : active;
  for (const link of links) {
    if (link.hash !== selected) link.removeAttribute("aria-current");
    else if (!link.hasAttribute("aria-current")) link.setAttribute("aria-current", "location");
  }

  if (!motion.matches) return;
  const height = decoration.offsetHeight;
  const progress = clamp(scrollY / Math.max(1, root.scrollHeight - innerHeight));
  decoration.style.setProperty("--progress", String(progress));
  if (playing) {
    const remaining = audience.getBoundingClientRect().top - top;
    turn(clamp(1 - remaining / height), remaining);
  }
}

// Tabbing across faces should reveal the focused link even before scrolling.
story.addEventListener("focusin", event => {
  if (!playing) return;
  const face = back.contains(event.target) ? back : front;
  if (face.style.opacity === "0" || (hero.contains(event.target) && hero.style.opacity === "0")) {
    (face === front ? hero : audience).scrollIntoView({ behavior: "instant" });
    paint();
  }
});

window.addEventListener("scroll", () => { frame ??= requestAnimationFrame(paint); }, { passive: true });
window.addEventListener("resize", layout);
window.addEventListener("hashchange", paint);
motion.addEventListener("change", layout);
document.fonts.ready.then(layout);
layout();

// Desktop systems only. Mobile clients and unknown platforms get equal choices.
function desktopPlatform(navigatorInfo) {
  const agent = navigatorInfo.userAgent || "";
  const platform = navigatorInfo.userAgentData?.platform || navigatorInfo.platform || "";
  if (navigatorInfo.userAgentData?.mobile || /Android|iPhone|iPad|iPod|CrOS/i.test(agent) ||
      /iPhone|iPad|iPod|Android|Chrome OS/i.test(platform) ||
      (/Mac/i.test(platform) && navigatorInfo.maxTouchPoints > 1)) return null;
  if (/Win/i.test(platform)) return "windows";
  if (/Mac/i.test(platform)) return "macos";
  if (/Linux/i.test(platform)) return "linux";
  return null;
}

const allDownloads = document.querySelector(".all-downloads");
const detected = desktopPlatform(navigator);
const recommended = detected && document.querySelector('[data-platform="' + detected + '"]');
if (recommended) {
  const platforms = recommended.parentElement;
  platforms.prepend(recommended);
  platforms.classList.add("has-recommendation");
  recommended.classList.add("recommended");
  const note = document.createElement("p");
  note.className = "platform-note";
  note.textContent = "Para seu computador";
  recommended.prepend(note);
  // Keep a visible action even if the release API is unavailable.
  recommended.append(allDownloads);
}

// Only offer a direct download when its exact filename is publicly listed.
async function loadRelease() {
  const repo = "AISCGre-BR/notker";
  try {
    const response = await fetch("https://api.github.com/repos/" + repo + "/releases/latest", {
      credentials: "omit", referrerPolicy: "no-referrer"
    });
    if (!response.ok) return;
    const { tag_name, assets } = await response.json();
    if (!/^v\d+\.\d+\.\d+$/.test(tag_name)) return;
    const names = new Set(assets.filter(asset => asset.state === "uploaded").map(asset => asset.name));
    for (const link of document.querySelectorAll("[data-asset]")) {
      if (!names.has(link.dataset.asset)) continue;
      link.href = "https://github.com/" + repo + "/releases/download/" + tag_name + "/" + link.dataset.asset;
      link.hidden = false;
    }
    if (recommended && recommended.querySelector("[data-asset]:not([hidden])")) {
      recommended.parentElement.after(allDownloads);
    }
    document.querySelector("#release").textContent = "Versão " + tag_name.slice(1) + (tag_name.startsWith("v0.") ? " para testes" : "");
  } catch {
    // Offline or rate limited: keep the static release link and instructions.
  }
}

if ("IntersectionObserver" in window) {
  const observer = new IntersectionObserver(entries => {
    if (!entries[0].isIntersecting) return;
    observer.disconnect();
    loadRelease();
  }, { rootMargin: "500px" });
  observer.observe(document.querySelector("#downloads"));
}

const notation = document.querySelector(".notation");
const switchNotation = notation.querySelector("button");
function showModern(modern) {
  notation.classList.toggle("modern", modern);
  switchNotation.textContent = modern ? "Ver notação quadrada" : "Ver notação moderna";
}

notation.classList.add("ready");
switchNotation.hidden = false;
if (motion.matches && "IntersectionObserver" in window) {
  const reveal = new IntersectionObserver(entries => {
    if (entries[0].intersectionRatio < .55) return;
    reveal.disconnect();
    showModern(true);
  }, { threshold: .55 });
  reveal.observe(notation);
  switchNotation.addEventListener("click", () => reveal.disconnect(), { once: true });
} else {
  showModern(true);
}
switchNotation.addEventListener("click", () => showModern(!notation.classList.contains("modern")));
