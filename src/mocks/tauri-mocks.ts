import { mockIPC } from "@tauri-apps/api/mocks";
import type {
  ActualizarRegistroInput,
  CampoFormulario_Serialize,
  Categoria,
  CrearRegistroInput,
  EliminarRegistrosLoteInput,
  FiltrarRegistrosInput_Deserialize,
  Registro_Serialize,
  TipoCategoria,
  ValorSql,
  FiltrarHistorialInput_Deserialize,
  HistorialPaginadoOutput_Serialize,
  HistorialRelacionItem_Serialize,
  TipoRelacion,
} from "@/bindings";

const delay = (ms = 600) => new Promise((r) => setTimeout(r, ms));

const ahoraIso = () => new Date().toISOString().slice(0, 16);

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

let mockCampos: CampoFormulario_Serialize[] = [
  {
    id: 1,
    orden_tabla: 1,
    entidad_id: 1,
    nombre_campo: "Código Patrimonial",
    tipo_input: "T",
    es_obligatorio: true,
    valor_defecto: null,
    help_tool: "Formato TI-LAP-000",
    descripcion: "TI-LAP-001",
    regexp_formato: "^TI-LAP-\\d{3}$",
    opciones: null,
    auto_opciones: false,
    unidades: null,
    currency: null,
    auto_date: false,
    auto_time: false,
  },
  {
    id: 2,
    orden_tabla: 2,
    entidad_id: 1,
    nombre_campo: "Marca",
    tipo_input: "S",
    es_obligatorio: true,
    valor_defecto: "Lenovo",
    help_tool: "Admite escribir marcas nuevas",
    descripcion: null,
    regexp_formato: null,
    opciones: [
      { id: 1, label: "Lenovo" },
      { id: 2, label: "Dell" },
      { id: 3, label: "HP" },
      { id: 4, label: "Apple" },
    ],
    auto_opciones: true,
    unidades: null,
    currency: null,
    auto_date: false,
    auto_time: false,
  },
  {
    id: 3,
    orden_tabla: 3,
    entidad_id: 1,
    nombre_campo: "RAM",
    tipo_input: "I",
    es_obligatorio: true,
    valor_defecto: "16",
    help_tool: "Memoria instalada",
    descripcion: null,
    regexp_formato: null,
    opciones: null,
    auto_opciones: false,
    unidades: "GB",
    currency: null,
    auto_date: false,
    auto_time: false,
  },
  {
    id: 4,
    orden_tabla: 4,
    entidad_id: 1,
    nombre_campo: "Precio",
    tipo_input: "C",
    es_obligatorio: false,
    valor_defecto: null,
    help_tool: "Costo de adquisición",
    descripcion: null,
    regexp_formato: null,
    opciones: null,
    auto_opciones: false,
    unidades: null,
    currency: "PEN",
    auto_date: false,
    auto_time: false,
  },
  {
    id: 5,
    orden_tabla: 5,
    entidad_id: 1,
    nombre_campo: "Fecha de compra",
    tipo_input: "D",
    es_obligatorio: false,
    valor_defecto: null,
    help_tool: null,
    descripcion: null,
    regexp_formato: null,
    opciones: null,
    auto_opciones: false,
    unidades: null,
    currency: null,
    auto_date: true,
    auto_time: false,
  },
  {
    id: 6,
    orden_tabla: 6,
    entidad_id: 1,
    nombre_campo: "Puertos",
    tipo_input: "M",
    es_obligatorio: false,
    valor_defecto: null,
    help_tool: "Conectividad física",
    descripcion: null,
    regexp_formato: null,
    opciones: [
      { id: 1, label: "USB-C" },
      { id: 2, label: "HDMI" },
      { id: 3, label: "Ethernet" },
      { id: 4, label: "Thunderbolt" },
    ],
    auto_opciones: false,
    unidades: null,
    currency: null,
    auto_date: false,
    auto_time: false,
  },
  {
    id: 7,
    orden_tabla: 7,
    entidad_id: 1,
    nombre_campo: "Operativo",
    tipo_input: "B",
    es_obligatorio: false,
    valor_defecto: "true",
    help_tool: "Indica si está listo para asignar",
    descripcion: null,
    regexp_formato: null,
    opciones: null,
    auto_opciones: false,
    unidades: null,
    currency: null,
    auto_date: false,
    auto_time: false,
  },
  {
    id: 8,
    orden_tabla: 8,
    entidad_id: 1,
    nombre_campo: "Observaciones",
    tipo_input: "A",
    es_obligatorio: false,
    valor_defecto: null,
    help_tool: null,
    descripcion: "Notas adicionales...",
    regexp_formato: null,
    opciones: null,
    auto_opciones: false,
    unidades: null,
    currency: null,
    auto_date: false,
    auto_time: false,
  },
];

let nextRegistroId = 7;

let mockRegistros: Registro_Serialize[] = [
  {
    id: 1,
    categoria_id: 1,
    json_values: {
      "Código Patrimonial": "TI-LAP-001",
      Marca: "Lenovo",
      RAM: 16,
      Precio: 4250.5,
      "Fecha de compra": "2026-01-15",
      Puertos: ["USB-C", "HDMI", "Ethernet"],
      Operativo: true,
      Observaciones: "ThinkPad T14 Gen 4 - Gerencia",
    },
    fecha_hora_creacion: "2026-01-15T09:30",
    fecha_hora_actualizacion: "2026-02-10T14:20",
  },
  {
    id: 2,
    categoria_id: 1,
    json_values: {
      "Código Patrimonial": "TI-LAP-002",
      Marca: "Dell",
      RAM: 32,
      Precio: 5890,
      "Fecha de compra": "2026-02-04",
      Puertos: ["USB-C", "HDMI", "Thunderbolt"],
      Operativo: true,
      Observaciones: "Latitude 5540 - Desarrollo",
    },
    fecha_hora_creacion: "2026-02-04T11:00",
    fecha_hora_actualizacion: "2026-02-04T11:00",
  },
  {
    id: 3,
    categoria_id: 1,
    json_values: {
      "Código Patrimonial": "TI-LAP-003",
      Marca: "HP",
      RAM: 8,
      Precio: 2799.9,
      "Fecha de compra": "2025-11-20",
      Puertos: ["USB-C", "HDMI"],
      Operativo: false,
      Observaciones: "Batería inflada, pendiente cambio",
    },
    fecha_hora_creacion: "2025-11-20T16:45",
    fecha_hora_actualizacion: "2026-03-01T10:15",
  },
  {
    id: 4,
    categoria_id: 1,
    json_values: {
      "Código Patrimonial": "TI-LAP-004",
      Marca: "Apple",
      RAM: 16,
      Precio: 7499,
      "Fecha de compra": "2026-03-12",
      Puertos: ["USB-C", "Thunderbolt"],
      Operativo: true,
      Observaciones: "MacBook Pro M3 - Diseño",
    },
    fecha_hora_creacion: "2026-03-12T08:15",
    fecha_hora_actualizacion: "2026-03-12T08:15",
  },
  {
    id: 5,
    categoria_id: 1,
    json_values: {
      "Código Patrimonial": "TI-LAP-005",
      Marca: "Lenovo",
      RAM: 16,
      Precio: 3980,
      "Fecha de compra": "2026-04-02",
      Puertos: ["USB-C", "Ethernet"],
      Operativo: true,
      Observaciones: null,
    },
    fecha_hora_creacion: "2026-04-02T15:00",
    fecha_hora_actualizacion: "2026-04-02T15:00",
  },
  {
    id: 6,
    categoria_id: 1,
    json_values: {
      "Código Patrimonial": "TI-LAP-006",
      Marca: "Dell",
      RAM: 8,
      Precio: 3150,
      "Fecha de compra": "2025-09-18",
      Puertos: ["HDMI", "Ethernet"],
      Operativo: false,
      Observaciones: "En almacén de soporte",
    },
    fecha_hora_creacion: "2025-09-18T12:10",
    fecha_hora_actualizacion: "2026-01-22T17:40",
  },
];

const mockTiposRelacion: TipoRelacion[] = [
  {
    id: 1,
    nombre: "Asignado a",
    categoria_origen_id: 1, // Laptops
    categoria_destino_id: 3, // Trabajadores
    cardinalidad: "N:1",
    guardar_historial: true,
  },
  {
    id: 2,
    nombre: "Ubicado en",
    categoria_origen_id: 1, // Laptops
    categoria_destino_id: 20, // Sedes y Áreas
    cardinalidad: "N:1",
    guardar_historial: true,
  },
  {
    id: 3,
    nombre: "En mantenimiento con",
    categoria_origen_id: 1, // Laptops
    categoria_destino_id: 19, // Proveedores y Contratistas
    cardinalidad: "N:1",
    guardar_historial: true,
  },
  {
    id: 4,
    nombre: "Conectado a",
    categoria_origen_id: 1, // Laptops
    categoria_destino_id: 2, // Monitores
    cardinalidad: "1:N",
    guardar_historial: true,
  },
];

const mockHistorialRelaciones: HistorialRelacionItem_Serialize[] = [
  {
    id: 10,
    tipo_relacion_id: 1,
    origen_id: 1,
    destino_id: 305,
    fecha_hora_inicio: "2026-11-28T09:15",
    fecha_hora_fin: null,
  },
  {
    id: 9,
    tipo_relacion_id: 4,
    origen_id: 1,
    destino_id: 202,
    fecha_hora_inicio: "2026-11-28T09:20",
    fecha_hora_fin: null,
  },
  {
    id: 8,
    tipo_relacion_id: 2,
    origen_id: 1,
    destino_id: 2001,
    fecha_hora_inicio: "2026-10-10T14:00",
    fecha_hora_fin: null,
  },
  {
    id: 7,
    tipo_relacion_id: 3,
    origen_id: 3,
    destino_id: 1902,
    fecha_hora_inicio: "2026-09-05T11:30",
    fecha_hora_fin: "2026-09-18T17:45",
  },
  {
    id: 6,
    tipo_relacion_id: 1,
    origen_id: 2,
    destino_id: 301,
    fecha_hora_inicio: "2026-08-12T08:40",
    fecha_hora_fin: null,
  },
  {
    id: 5,
    tipo_relacion_id: 1,
    origen_id: 1,
    destino_id: 302,
    fecha_hora_inicio: "2026-05-03T10:00",
    fecha_hora_fin: "2026-11-20T18:00",
  },
  {
    id: 4,
    tipo_relacion_id: 4,
    origen_id: 2,
    destino_id: 204,
    fecha_hora_inicio: "2026-04-15T15:10",
    fecha_hora_fin: "2026-08-01T12:00",
  },
  {
    id: 3,
    tipo_relacion_id: 2,
    origen_id: 1,
    destino_id: 2003,
    fecha_hora_inicio: "2026-01-16T09:00",
    fecha_hora_fin: "2026-10-10T13:55",
  },
  {
    id: 2,
    tipo_relacion_id: 3,
    origen_id: 6,
    destino_id: 1901,
    fecha_hora_inicio: "2025-12-01T16:20",
    fecha_hora_fin: "2025-12-14T10:00",
  },
  {
    id: 1,
    tipo_relacion_id: null, // Caso borde: tipo de relación borrado (cae a color neutro)
    origen_id: 1,
    destino_id: null,
    fecha_hora_inicio: "2025-11-10T08:00",
    fecha_hora_fin: "2025-11-25T17:00",
  },
];

/** Simula `auto_opciones`: si se guarda una marca nueva, la agrega a `mockCampos` */
function sincronizarAutoOpcionesMock(
  categoriaId: number,
  jsonValues: Record<string, ValorSql>,
) {
  mockCampos = mockCampos.map((campo) => {
    if (
      campo.entidad_id !== categoriaId ||
      !campo.auto_opciones ||
      (campo.tipo_input !== "S" && campo.tipo_input !== "M")
    ) {
      return campo;
    }

    const raw = jsonValues[campo.nombre_campo];
    const candidatos = Array.isArray(raw)
      ? raw.map(String)
      : typeof raw === "string"
        ? [raw]
        : [];

    const existentes = [...(campo.opciones ?? [])];
    let nextId = existentes.reduce((max, o) => Math.max(max, o.id), 0) + 1;
    let cambio = false;

    for (const item of candidatos) {
      const limpio = item.trim();
      if (!limpio) continue;
      const yaExiste = existentes.some(
        (o) => o.label.toLowerCase() === limpio.toLowerCase(),
      );
      if (!yaExiste) {
        existentes.push({ id: nextId++, label: limpio });
        cambio = true;
      }
    }

    return cambio ? { ...campo, opciones: existentes } : campo;
  });
}

export function setupTauriMocks() {
  mockIPC(async (cmd, args) => {
    await delay();
    const payload = (args ?? {}) as Record<string, any>;

    switch (cmd) {
      // --- Categorías ---
      case "obtener_categorias": {
        const tipo = payload.tipo as TipoCategoria | null;
        return tipo
          ? mockCategorias.filter((c) => c.tipo === tipo)
          : [...mockCategorias];
      }

      case "obtener_categoria_por_id": {
        const cat = mockCategorias.find((c) => c.id === payload.id);
        if (!cat) {
          throw {
            code: "NotFound",
            message: `No existe la categoría #${payload.id}.`,
          };
        }
        return cat;
      }

      case "obtener_campos_por_categoria": {
        const propios = mockCampos.filter(
          (c) => c.entidad_id === payload.categoriaId,
        );
        if (propios.length > 0) return propios.map((c) => ({ ...c }));
        // Fallback para probar el resto de categorías sin definir 20 esquemas
        return mockCampos.map((c) => ({
          ...c,
          entidad_id: payload.categoriaId,
        }));
      }

      case "eliminar_categoria":
        mockCategorias = mockCategorias.filter((c) => c.id !== payload.id);
        return null;

      // --- Registros ---
      case "obtener_registros": {
        const input = payload.input as FiltrarRegistrosInput_Deserialize;
        return mockRegistros
          .filter((r) => r.categoria_id === input.categoria_id)
          .map((r) => ({ ...r, json_values: { ...r.json_values } }));
      }

      case "crear_registro": {
        const input = payload.input as CrearRegistroInput;
        const cat = mockCategorias.find((c) => c.id === input.categoria_id);
        if (!cat) {
          throw {
            code: "NotFound",
            message: `La categoría #${input.categoria_id} no existe.`,
          };
        }

        const ts = cat.registrar_fechas ? ahoraIso() : null;
        const nuevo: Registro_Serialize = {
          id: nextRegistroId++,
          categoria_id: input.categoria_id,
          json_values: { ...input.json_values },
          fecha_hora_creacion: ts,
          fecha_hora_actualizacion: ts,
        };

        sincronizarAutoOpcionesMock(input.categoria_id, input.json_values);
        mockRegistros = [nuevo, ...mockRegistros];
        return { ...nuevo, json_values: { ...nuevo.json_values } };
      }

      case "actualizar_registro": {
        const input = payload.input as ActualizarRegistroInput;
        const idx = mockRegistros.findIndex((r) => r.id === input.id);
        if (idx === -1) {
          throw {
            code: "NotFound",
            message: `No existe el registro #${input.id}.`,
          };
        }

        const actual = mockRegistros[idx]!;
        const cat = mockCategorias.find((c) => c.id === actual.categoria_id);
        const actualizado: Registro_Serialize = {
          ...actual,
          json_values: { ...input.json_values },
          fecha_hora_actualizacion: cat?.registrar_fechas
            ? ahoraIso()
            : actual.fecha_hora_actualizacion,
        };

        sincronizarAutoOpcionesMock(actual.categoria_id, input.json_values);
        mockRegistros[idx] = actualizado;
        return { ...actualizado, json_values: { ...actualizado.json_values } };
      }

      case "eliminar_registro": {
        const existe = mockRegistros.some((r) => r.id === payload.id);
        if (!existe) {
          throw {
            code: "NotFound",
            message: `El registro #${payload.id} no existe.`,
          };
        }
        mockRegistros = mockRegistros.filter((r) => r.id !== payload.id);
        return null;
      }

      case "eliminar_registros_lote": {
        const input = payload.input as EliminarRegistrosLoteInput;
        const idSet = new Set(input.ids);
        const antes = mockRegistros.length;
        mockRegistros = mockRegistros.filter((r) => !idSet.has(r.id));
        return antes - mockRegistros.length;
      }

      // --- Relaciones e Historial ---
      case "obtener_tipos_relacion": {
        const catId = payload.categoriaId as number | null;
        return catId !== null
          ? mockTiposRelacion.filter(
              (t) =>
                t.categoria_origen_id === catId ||
                t.categoria_destino_id === catId,
            )
          : [...mockTiposRelacion];
      }

      case "obtener_historial_relaciones": {
        const input = payload.input as FiltrarHistorialInput_Deserialize;
        let filtrados = [...mockHistorialRelaciones];

        if (input.registro_id != null) {
          filtrados = filtrados.filter(
            (h) =>
              h.origen_id === input.registro_id ||
              h.destino_id === input.registro_id,
          );
        }

        if (input.tipo_relacion_id != null) {
          filtrados = filtrados.filter(
            (h) => h.tipo_relacion_id === input.tipo_relacion_id,
          );
        }

        if (input.solo_activas) {
          filtrados = filtrados.filter((h) => h.fecha_hora_fin === null);
        }

        if (input.cursor_id != null) {
          filtrados = filtrados.filter((h) => h.id < input.cursor_id!);
        }

        const limit = Math.max(1, input.limit || 10);
        const page = filtrados.slice(0, limit);
        const hasMore = filtrados.length > limit;

        const salida: HistorialPaginadoOutput_Serialize = {
          items: page,
          next_cursor: hasMore ? (page[page.length - 1]?.id ?? null) : null,
        };
        return salida;
      }

      default:
        throw { code: "NotFound", message: `Comando no mockeado: ${cmd}` };
    }
  });
}
