import { mockIPC } from "@tauri-apps/api/mocks";
import type {
  CampoFormulario_Serialize,
  Categoria,
  TipoCategoria,
} from "@/bindings";

const delay = (ms = 1200) => new Promise((r) => setTimeout(r, ms));

let mockCategorias: Categoria[] = [
  {
    id: 1,
    icono: "laptop",
    nombre: "Laptops",
    tipo: "C",
    registrar_fechas: true,
  },
  {
    id: 2,
    icono: "monitor",
    nombre: "Monitores",
    tipo: "C",
    registrar_fechas: true,
  },
  {
    id: 3,
    icono: "users",
    nombre: "Trabajadores",
    tipo: "P",
    registrar_fechas: true,
  },
  {
    id: 4,
    icono: "pc-case",
    nombre: "PCs de Escritorio",
    tipo: "C",
    registrar_fechas: true,
  },
  {
    id: 5,
    icono: "mouse",
    nombre: "Mouses",
    tipo: "C",
    registrar_fechas: false,
  },
  {
    id: 6,
    icono: "keyboard",
    nombre: "Teclados",
    tipo: "C",
    registrar_fechas: false,
  },
  {
    id: 7,
    icono: "smartphone",
    nombre: "Celulares Corporativos",
    tipo: "C",
    registrar_fechas: true,
  },
  {
    id: 8,
    icono: "tablet",
    nombre: "Tablets",
    tipo: "C",
    registrar_fechas: true,
  },
  {
    id: 9,
    icono: "printer",
    nombre: "Impresoras y Escáneres",
    tipo: "C",
    registrar_fechas: true,
  },
  {
    id: 10,
    icono: "server",
    nombre: "Servidores",
    tipo: "C",
    registrar_fechas: true,
  },
  {
    id: 11,
    icono: "router",
    nombre: "Routers y Switches",
    tipo: "C",
    registrar_fechas: true,
  },
  {
    id: 12,
    icono: "hard-drive",
    nombre: "Discos Externos y NAS",
    tipo: "C",
    registrar_fechas: false,
  },
  {
    id: 13,
    icono: "headphones",
    nombre: "Audífonos y Headsets",
    tipo: "C",
    registrar_fechas: false,
  },
  {
    id: 14,
    icono: "webcam",
    nombre: "Cámaras Web",
    tipo: "C",
    registrar_fechas: false,
  },
  {
    id: 15,
    icono: "battery-charging",
    nombre: "UPS y Estabilizadores",
    tipo: "C",
    registrar_fechas: true,
  },
  {
    id: 16,
    icono: "cable",
    nombre: "Cables y Adaptadores",
    tipo: "C",
    registrar_fechas: false,
  },
  {
    id: 17,
    icono: "key-round",
    nombre: "Licencias de Software",
    tipo: "C",
    registrar_fechas: true,
  },
  {
    id: 18,
    icono: "user-check",
    nombre: "Directivos y Gerencia",
    tipo: "P",
    registrar_fechas: true,
  },
  {
    id: 19,
    icono: "briefcase",
    nombre: "Proveedores y Contratistas",
    tipo: "P",
    registrar_fechas: true,
  },
  {
    id: 20,
    icono: "building-2",
    nombre: "Sedes y Áreas",
    tipo: "P",
    registrar_fechas: false,
  },
];

const mockCampos: CampoFormulario_Serialize[] = [
  {
    id: 1,
    orden_tabla: 1,
    entidad_id: 1,
    nombre_campo: "Código Patrimonial",
    tipo_input: "T",
    es_obligatorio: true,
    valor_defecto: null,
    help_tool: "Ej. TI-LAP-001",
    descripcion: null,
    regexp_formato: null,
    opciones: null,
    auto_opciones: false,
    unidades: null,
    currency: null,
    auto_date: false,
    auto_time: false,
  },
];

export function setupTauriMocks() {
  mockIPC(async (cmd, args) => {
    await delay();
    const payload = args as Record<string, any>;

    switch (cmd) {
      case "obtener_categorias": {
        const tipo = payload.tipo as TipoCategoria | null;
        return tipo
          ? mockCategorias.filter((c) => c.tipo === tipo)
          : [...mockCategorias];
      }

      case "obtener_categoria_por_id": {
        const cat = mockCategorias.find((c) => c.id === payload.id);
        if (!cat)
          throw {
            code: "NotFound",
            message: `No existe la categoría #${payload.id}.`,
          };
        return cat;
      }

      case "obtener_campos_por_categoria":
        return mockCampos.map((c) => ({
          ...c,
          entidad_id: payload.categoriaId,
        }));

      case "eliminar_categoria":
        mockCategorias = mockCategorias.filter((c) => c.id !== payload.id);
        return null;

      default:
        throw { code: "NotFound", message: `Comando no mockeado: ${cmd}` };
    }
  });
}
