import faviconSvg from "./favicon.svg?raw";
import themes from "./themes";

type ThemeName = keyof typeof themes;

const storageKey = "theme";
export const themeNames = Object.keys(themes) as ThemeName[];

export function getSavedTheme(): ThemeName {
  try {
    const saved = localStorage.getItem(storageKey);
    return themeNames.find((name) => name === saved) ?? "classic";
  } catch (reason) {
    console.error("Could not read saved theme:", reason);
    return "classic";
  }
}

export function saveTheme(theme: ThemeName) {
  try {
    localStorage.setItem(storageKey, theme);
  } catch (reason) {
    console.error("Could not save theme:", reason);
  }
}

const favicon = document.querySelector<HTMLLinkElement>('link[rel="icon"]')!;
const faviconDocument = new DOMParser().parseFromString(
  faviconSvg,
  "image/svg+xml",
);
if (faviconDocument.querySelector("parsererror"))
  throw new Error("Could not parse favicon SVG");

export function applyTheme(theme: ThemeName) {
  document.documentElement.dataset.theme = theme;

  const color = getComputedStyle(document.documentElement)
    .getPropertyValue("--main-color")
    .trim();
  if (!CSS.supports("color", color)) {
    throw new TypeError(`Invalid favicon color: ${color}`);
  }
  faviconDocument.documentElement.setAttribute("stroke", color);
  favicon.href = `data:image/svg+xml,${encodeURIComponent(
    new XMLSerializer().serializeToString(faviconDocument.documentElement),
  )}`;
}
