export interface CategoryIconDef {
  label: string;
  icon: string;
}

export const CATEGORY_ICONS: Record<string, CategoryIconDef> = {
  folder: { label: "Carpeta", icon: "pi pi-folder" },
  laptop: { label: "Laptop", icon: "pi pi-laptop" },
  monitor: { label: "Monitor", icon: "pi pi-desktop" },
  mouse: { label: "Mouse / Periférico", icon: "pi pi-sliders-v" },
  keyboard: { label: "Teclado", icon: "pi pi-th-large" },
  smartphone: { label: "Celular", icon: "pi pi-mobile" },
  tablet: { label: "Tablet", icon: "pi pi-tablet" },
  printer: { label: "Impresora", icon: "pi pi-print" },
  server: { label: "Servidor", icon: "pi pi-server" },
  storage: { label: "Almacenamiento", icon: "pi pi-database" },
  cpu: { label: "Componente / CPU", icon: "pi pi-microchip" },
  power: { label: "Cargador / Energía", icon: "pi pi-bolt" },
  cable: { label: "Cable / Adaptador", icon: "pi pi-link" },
  headphones: { label: "Audio / Diadema", icon: "pi pi-headphones" },
  wifi: { label: "Red / Router", icon: "pi pi-wifi" },
  package: { label: "Kit / Paquete", icon: "pi pi-inbox" },
  box: { label: "Caja / Equipo", icon: "pi pi-box" },
  users: { label: "Grupo / Personal", icon: "pi pi-users" },
  user: { label: "Persona", icon: "pi pi-user" },
  "user-check": { label: "Responsable", icon: "pi pi-id-card" },
  briefcase: { label: "Cargo / Área", icon: "pi pi-briefcase" },
  building: { label: "Sede / Oficina", icon: "pi pi-building" },
  wrench: { label: "Herramienta", icon: "pi pi-wrench" },
  tag: { label: "Etiqueta / Otro", icon: "pi pi-tag" },
};
