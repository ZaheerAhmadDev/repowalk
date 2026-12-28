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
const versions = all(".toggle button");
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
    const screen = document.querySelector(".screen");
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

const player = document.querySelector("video");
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
