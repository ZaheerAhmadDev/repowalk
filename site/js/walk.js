"use strict";

const all = (selector) => [...document.querySelectorAll(selector)];
function select(buttons, current) {
  buttons.forEach((button) =>
    button.setAttribute("aria-pressed", String(button === current)),
  );
}

const files = all(".node");
function inspect(file) {
  select(files, file);
  document.querySelector(".evidence strong").textContent = file.dataset.path;
  document.querySelector(".evidence code").textContent = file.dataset.code;
}
files.forEach((file) => file.addEventListener("click", () => inspect(file)));
const versions = all(".demo .toggle button");
versions.forEach((toggle, index) =>
  toggle.addEventListener("click", () => {
    select(versions, toggle);
    const before = index === 0;
    document.querySelector(".demo").classList.toggle("before", before);
    files[1].hidden = files[2].hidden = before;
    files[5].dataset.code = before
      ? "postage += shipping.rates.zone_fee(zone)"
      : "postage += international_fee(zone)";
    const active = files.find(
      (file) => file.getAttribute("aria-pressed") === "true",
    );
    inspect(active.hidden ? files[3] : active);
  }),
);

const views = all(".choices button");
views.forEach((view) =>
  view.addEventListener("click", () => {
    select(views, view);
    const screen = document.querySelector(".gallery .screen");
    const image = screen.querySelector("img");
    screen.href = image.src = "media/" + view.dataset.image + ".webp";
    image.alt = view.dataset.alt;
  }),
);

all(".copy").forEach((button) =>
  button.addEventListener("click", async () => {
    const source = button.previousElementSibling;
    try {
      await navigator.clipboard.writeText(source.textContent);
      button.textContent = "Copied";
    } catch {
      const range = document.createRange();
      range.selectNodeContents(source);
      const selection = window.getSelection();
      selection.removeAllRanges();
      selection.addRange(range);
      button.textContent = "Selected";
    }
    setTimeout(() => {
      button.textContent = "Copy";
    }, 2000);
  }),
);

const player = document.querySelector(".theater video");
if (player) {
  const chapters = all("[data-time]");
  chapters.forEach((button) =>
    button.addEventListener("click", () => {
      player.currentTime = Number(button.dataset.time);
      player.play().catch(() => player.focus());
    }),
  );
  const sync = () => {
    const active = chapters
      .filter(
        (button) => Number(button.dataset.time) <= player.currentTime + 0.01,
      )
      .pop();
    chapters.forEach((button) =>
      button.setAttribute("aria-current", String(button === active)),
    );
  };
  sync();
  player.addEventListener("timeupdate", sync);
}

const film = document.querySelector("#film");
if (film) {
  const layouts = all("[data-layout]");
  const changeLayout = (layout) => {
    const format = layout.dataset.layout;
    select(layouts, layout);
    if (film.getAttribute("src") === "media/launch-" + format + ".mp4") return;
    const time = film.ended ? 0 : film.currentTime;
    const playing = !film.paused;
    film.dataset.layout = format;
    film.poster = "media/" + format + ".webp";
    film.src = "media/launch-" + format + ".mp4";
    if (time) film.currentTime = time;
    if (playing) film.play().catch(() => film.focus());
  };
  layouts.forEach((button) =>
    button.addEventListener("click", () => changeLayout(button)),
  );
  if (window.matchMedia("(max-width: 630px)").matches) changeLayout(layouts[1]);
}

const shots = all(".thumbnails a");
if (shots.length) {
  const controls = document.querySelector(".gallery-controls");
  const [previous, next] = controls.querySelectorAll("button");
  const preview = document.querySelector(".showcase .screen");
  const caption = document.querySelector(".showcase figcaption");
  const image = preview.querySelector("img");
  let current = 0;

  function showShot(index) {
    shots[current].removeAttribute("aria-current");
    current = (index + shots.length) % shots.length;
    const shot = shots[current];
    const title = shot.textContent.trim();
    shot.setAttribute("aria-current", "true");
    preview.href = image.src = shot.getAttribute("href");
    image.alt = title + " — " + shot.dataset.caption;
    caption.querySelector("strong").textContent = title;
    caption.querySelector("span").textContent = shot.dataset.caption;
    controls.querySelector("span").textContent =
      String(current + 1).padStart(2, "0") + " / " + shots.length;
    const rail = shot.parentElement;
    rail.scrollLeft = shot.offsetLeft - (rail.clientWidth - shot.offsetWidth) / 2;
  }

  controls.hidden = false;
  previous.addEventListener("click", () => showShot(current - 1));
  next.addEventListener("click", () => showShot(current + 1));
  shots.forEach((shot, index) => {
    shot.addEventListener("click", (event) => {
      if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
      event.preventDefault();
      showShot(index);
    });
    shot.addEventListener("keydown", (event) => {
      if (event.key !== "ArrowLeft" && event.key !== "ArrowRight") return;
      event.preventDefault();
      showShot(index + (event.key === "ArrowLeft" ? -1 : 1));
      shots[current].focus({ preventScroll: true });
    });
  });
}
