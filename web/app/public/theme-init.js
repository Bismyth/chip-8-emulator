try {
  document.documentElement.dataset.theme = localStorage.getItem("theme") || "classic";
} catch (reason) {
  console.error("Could not read saved theme:", reason);
  document.documentElement.dataset.theme = "classic";
}
