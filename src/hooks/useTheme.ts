import { useEffect } from "react";
import { useDockStore } from "../store/dockStore";

export function useTheme() {
  const mode = useDockStore((state) => state.settings.themeMode);

  useEffect(() => {
    const media = window.matchMedia("(prefers-color-scheme: dark)");
    const apply = () => {
      const resolved = mode === "system" ? (media.matches ? "obsidian" : "cloud") : mode;
      document.documentElement.dataset.theme = resolved;
      document.documentElement.style.colorScheme = resolved === "obsidian" ? "dark" : "light";
      document
        .querySelector('meta[name="color-scheme"]')
        ?.setAttribute("content", mode === "system" ? "light dark" : resolved === "obsidian" ? "dark" : "light");
    };
    apply();
    media.addEventListener("change", apply);
    return () => media.removeEventListener("change", apply);
  }, [mode]);
}
