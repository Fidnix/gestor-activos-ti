import { createApp } from "vue";
import { createRouter, createWebHistory } from "vue-router";
import { routes } from "vue-router/auto-routes";
import PrimeVue from "primevue/config";
import Aura from "@primeuix/themes/aura";
import App from "./App.vue";
import "./style.css";
import { ToastService } from "primevue";
import { isTauri } from "@tauri-apps/api/core";
import ConfirmationService from "primevue/confirmationservice";

if (!isTauri() || import.meta.env.VITE_USE_MOCKS === "true") {
  const { setupTauriMocks } = await import("./mocks/tauri-mocks");
  setupTauriMocks();
}

const router = createRouter({
  history: createWebHistory(),
  routes,
});

createApp(App)
  .use(router)
  .use(ToastService)
  .use(ConfirmationService)
  .use(PrimeVue, {
    theme: {
      preset: Aura,
      options: {
        darkModeSelector: ".dark",
      },
    },
  })
  .mount("#app");
