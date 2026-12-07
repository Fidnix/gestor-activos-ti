import { readonly, ref } from "vue";

const STORAGE_KEY = "app-dark-mode";
const DARK_CLASS = "dark";

function getInitialDarkMode(): boolean {
  if (typeof window === "undefined") return false;

  const saved = localStorage.getItem(STORAGE_KEY);
  if (saved !== null) {
    return saved === "true";
  }

  return window.matchMedia("(prefers-color-scheme: dark)").matches;
}

function applyDarkClass(dark: boolean): void {
  if (typeof document === "undefined") return;
  document.documentElement.classList.toggle(DARK_CLASS, dark);
}

// Estado global compartido
const isDark = ref<boolean>(getInitialDarkMode());
applyDarkClass(isDark.value);

// Si el usuario nunca fijó preferencia manual, sigue los cambios del SO en vivo
if (typeof window !== "undefined") {
  window
    .matchMedia("(prefers-color-scheme: dark)")
    .addEventListener("change", (e) => {
      if (localStorage.getItem(STORAGE_KEY) === null) {
        isDark.value = e.matches;
        applyDarkClass(e.matches);
      }
    });
}

export function useDarkMode() {
  function setDarkMode(value: boolean) {
    isDark.value = value;
    applyDarkClass(value);
    localStorage.setItem(STORAGE_KEY, String(value));
  }

  function toggleDarkMode() {
    setDarkMode(!isDark.value);
  }

  return {
    isDark: readonly(isDark),
    toggleDarkMode,
    setDarkMode,
  };
}
