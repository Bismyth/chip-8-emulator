import roms from "./roms";
import { applyTheme, getSavedTheme } from "./theme";

applyTheme(getSavedTheme());

const list = document.querySelector<HTMLUListElement>("#rom-attributions")!;

for (const rom of roms) {
  const item = document.createElement("li");
  const name = document.createElement("strong");
  name.textContent = rom.name;
  item.append(name, document.createElement("br"));
  item.append("Author: ");
  const aTitle = rom.author ?? "Unknown";
  if (rom.author_url) {
    const link = document.createElement("a");
    link.href = rom.author_url;
    link.textContent = aTitle;
    item.append(link);
  } else {
    item.append(aTitle);
  }

  item.append(document.createElement("br"));
  if (rom.source) {
    const link = document.createElement("a");
    link.href = rom.source;
    link.textContent = "Source";
    item.append(link);
  }

  list.append(item);
}
