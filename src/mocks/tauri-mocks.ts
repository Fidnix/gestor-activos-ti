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
  ActualizarFormatoInput_Deserialize,
  CrearFormatoInput_Deserialize,
  FormatoExportacion_Serialize,
  GenerarDocumentoInput,
  GenerarDocumentoOutput,
  InspeccionSqlOutput,
  ActualizarTipoRelacionInput,
  CrearTipoRelacionInput,
  TipoRelacion,
  CrearRelacionInput,
  FiltrarRelacionesInput_Deserialize,
  Relacion,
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
  {
    id: 301,
    categoria_id: 3,
    json_values: { Nombres: "Carlos Mendoza", Área: "Tecnología" },
    fecha_hora_creacion: "2025-05-10T09:00",
    fecha_hora_actualizacion: "2025-05-10T09:00",
  },
  {
    id: 302,
    categoria_id: 3,
    json_values: { Nombres: "Ana Torres", Área: "Finanzas" },
    fecha_hora_creacion: "2025-06-18T10:30",
    fecha_hora_actualizacion: "2025-06-18T10:30",
  },
  {
    id: 305,
    categoria_id: 3,
    json_values: { Nombres: "Luis Paredes", Área: "Operaciones" },
    fecha_hora_creacion: "2025-08-01T08:45",
    fecha_hora_actualizacion: "2025-08-01T08:45",
  },
];

let nextTipoRelacionId = 5;
let mockTiposRelacion: TipoRelacion[] = [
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

let nextFormatoId = 5;

let mockFormatos: FormatoExportacion_Serialize[] = [
  {
    id: 1,
    nombre: "Acta de entrega de equipo",
    tipo_formato: "docx",
    nombre_formato: "acta_entrega_{codigo_patrimonial}_@YYYY-@MM",
    ruta_archivo: "/AppData/formatos/1733500100_acta_entrega_base.docx",
    consulta_sql:
      "SELECT v_laptops.codigo_patrimonial, v_laptops.marca, v_trabajadores.nombres AS responsable\n" +
      "FROM v_laptops\n" +
      "JOIN Relaciones r_1 ON r_1.origen_id = v_laptops.id AND r_1.tipo_relacion_id = 1\n" +
      "JOIN v_trabajadores ON v_trabajadores.id = r_1.destino_id\n" +
      "WHERE v_laptops.id = $laptop_id AND v_trabajadores.id = $trabajador_id",
    mapeo_parametros: [
      { tipo_input: "Select", token: "$laptop_id", categoria_id: 1 },
      { tipo_input: "Select", token: "$trabajador_id", categoria_id: 3 },
      { tipo_input: "Date", token: "$fecha_entrega", default_now: true },
    ],
    mapeo_etiquetas: [
      { token: "codigo_patrimonial", tag: "{codigo}", es_lista: false },
      { token: "marca", tag: "{marca}", es_lista: false },
      { token: "responsable", tag: "{responsable}", es_lista: false },
    ],
    generar_multiples_archivos: false,
  },
  {
    id: 2,
    nombre: "Inventario consolidado de laptops",
    tipo_formato: "xlsx",
    nombre_formato: "inventario_laptops_@YYYY-@MM-@DD",
    ruta_archivo: "/AppData/formatos/1733500200_inventario_base.xlsx",
    consulta_sql:
      "SELECT id, codigo_patrimonial, marca, ram, precio\n" +
      "FROM v_laptops\n" +
      "WHERE marca LIKE $marca_filtro",
    mapeo_parametros: [
      { tipo_input: "Text", token: "$marca_filtro", default_value: "%" },
    ],
    mapeo_etiquetas: [
      { token: "codigo_patrimonial", tag: "{codigo}", es_lista: true },
      { token: "marca", tag: "{marca}", es_lista: true },
      { token: "ram", tag: "{ram}", es_lista: true },
      { token: "precio", tag: "{precio}", es_lista: true },
    ],
    generar_multiples_archivos: false,
  },
  {
    id: 3,
    nombre: "Exportación rápida CSV de activos",
    tipo_formato: "csv",
    nombre_formato: "export_laptops_@YYYY@MM@DD",
    ruta_archivo: null,
    consulta_sql:
      "SELECT id, codigo_patrimonial, marca, operativo FROM v_laptops",
    mapeo_parametros: [],
    mapeo_etiquetas: [
      {
        token: "codigo_patrimonial",
        tag: "Código Patrimonial",
        es_lista: false,
      },
      { token: "marca", tag: "Marca", es_lista: false },
    ],
    generar_multiples_archivos: false,
  },
  {
    id: 4,
    nombre: "Ficha técnica JSON por equipo",
    tipo_formato: "json",
    nombre_formato: "ficha_{codigo_patrimonial}",
    ruta_archivo: null,
    consulta_sql:
      "SELECT id, codigo_patrimonial, marca, ram, precio FROM v_laptops",
    mapeo_parametros: [],
    mapeo_etiquetas: [
      { token: "codigo_patrimonial", tag: "codigo", es_lista: false },
      { token: "marca", tag: "marca", es_lista: false },
      { token: "ram", tag: "ram_gb", es_lista: false },
    ],
    generar_multiples_archivos: true,
  },
];

function inspeccionarSqlMock(sql: string): InspeccionSqlOutput {
  const parametros_detectados = Array.from(
    new Set(sql.match(/\$[a-zA-Z0-9_]+/g) ?? []),
  );

  const selectMatch = /select\s+([\s\S]+?)\s+from\b/i.exec(sql);
  let columnas: string[] = [];

  if (selectMatch?.[1]) {
    const rawCols = selectMatch[1].trim();
    if (rawCols === "*") {
      columnas = ["id", "codigo_patrimonial", "marca", "ram", "precio"];
    } else {
      columnas = rawCols
        .split(",")
        .map((part) => {
          const clean = part.trim();
          const asMatch = /\bas\s+["`]?([a-zA-Z0-9_]+)["`]?$/i.exec(clean);
          if (asMatch?.[1]) return asMatch[1];
          const dotParts = clean.split(".");
          return (dotParts[dotParts.length - 1] ?? clean).replace(/["`]/g, "");
        })
        .filter(Boolean);
    }
  }

  return { columnas, parametros_detectados };
}

let nextRelacionId = 4;

let mockRelaciones: Relacion[] = [
  {
    id: 1,
    tipo_relacion_id: 1, // Laptops -> Trabajadores (Asignado a)
    origen_id: 1,
    destino_id: 305,
    fecha_hora_creacion: "2026-11-28T09:15",
  },
  {
    id: 2,
    tipo_relacion_id: 1,
    origen_id: 2,
    destino_id: 301,
    fecha_hora_creacion: "2026-08-12T08:40",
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

      // --- Diálogos nativos (para elegir plantilla y carpeta destino) ---
      case "plugin:dialog|open": {
        const opts = (payload.options ?? {}) as {
          directory?: boolean;
          filters?: { extensions?: string[] }[];
        };
        if (opts.directory) {
          return "/home/usuario/Documentos/Exportaciones";
        }
        const ext = opts.filters?.[0]?.extensions?.[0] ?? "docx";
        return `/home/usuario/Plantillas/plantilla_${Date.now()}.${ext}`;
      }

      // --- Formatos de Exportación ---
      case "obtener_formatos":
        return mockFormatos.map((f) => ({ ...f }));

      case "obtener_formato_por_id": {
        const fmt = mockFormatos.find((f) => f.id === payload.id);
        if (!fmt) {
          throw {
            code: "NotFound",
            message: `No existe el formato #${payload.id}.`,
          };
        }
        return { ...fmt };
      }

      case "crear_formato_exportacion": {
        const input = payload.input as CrearFormatoInput_Deserialize;
        const nuevoId = nextFormatoId++;
        const nuevo: FormatoExportacion_Serialize = {
          id: nuevoId,
          nombre: input.nombre,
          tipo_formato: input.tipo_formato,
          nombre_formato: input.nombre_formato,
          ruta_archivo: input.ruta_archivo ?? null,
          consulta_sql: input.consulta_sql,
          mapeo_parametros: input.mapeo_parametros.map((p) =>
            p.tipo_input === "Text"
              ? { ...p, default_value: p.default_value ?? null }
              : { ...p },
          ),
          mapeo_etiquetas: input.mapeo_etiquetas.map((e) => ({
            token: e.token,
            tag: e.tag,
            es_lista: Boolean(e.es_lista),
          })),
          generar_multiples_archivos: input.generar_multiples_archivos,
        };
        mockFormatos = [nuevo, ...mockFormatos];
        return nuevoId;
      }

      case "actualizar_formato_exportacion": {
        const input = payload.input as ActualizarFormatoInput_Deserialize;
        const idx = mockFormatos.findIndex((f) => f.id === input.id);
        if (idx === -1) {
          throw {
            code: "NotFound",
            message: `No existe el formato #${input.id}.`,
          };
        }

        mockFormatos[idx] = {
          id: input.id,
          nombre: input.nombre,
          tipo_formato: input.tipo_formato,
          nombre_formato: input.nombre_formato,
          ruta_archivo: input.ruta_archivo ?? null,
          consulta_sql: input.consulta_sql,
          mapeo_parametros: input.mapeo_parametros.map((p) =>
            p.tipo_input === "Text"
              ? { ...p, default_value: p.default_value ?? null }
              : { ...p },
          ),
          mapeo_etiquetas: input.mapeo_etiquetas.map((e) => ({
            token: e.token,
            tag: e.tag,
            es_lista: Boolean(e.es_lista),
          })),
          generar_multiples_archivos: input.generar_multiples_archivos,
        };
        return null;
      }

      case "eliminar_formato_exportacion": {
        const existe = mockFormatos.some((f) => f.id === payload.id);
        if (!existe) {
          throw {
            code: "NotFound",
            message: `El formato #${payload.id} no existe.`,
          };
        }
        mockFormatos = mockFormatos.filter((f) => f.id !== payload.id);
        return null;
      }

      case "inspeccionar_sql":
        return inspeccionarSqlMock(String(payload.consultaSql ?? ""));

      case "generar_documento": {
        const input = payload.input as GenerarDocumentoInput;
        const fmt = mockFormatos.find((f) => f.id === input.formato_id);
        if (!fmt) {
          throw {
            code: "NotFound",
            message: `No existe el formato #${input.formato_id}.`,
          };
        }

        const baseDir = input.ruta_destino.replace(/[\\/]+$/, "");
        const slug = fmt.nombre
          .toLowerCase()
          .replace(/[^a-z0-9]+/g, "_")
          .replace(/^_|_$/g, "");

        const archivos_generados = fmt.generar_multiples_archivos
          ? [
              `${baseDir}/${slug}_TI-LAP-001.${fmt.tipo_formato}`,
              `${baseDir}/${slug}_TI-LAP-002.${fmt.tipo_formato}`,
            ]
          : [
              `${baseDir}/${slug}_${new Date().toISOString().slice(0, 10)}.${fmt.tipo_formato}`,
            ];

        const salida: GenerarDocumentoOutput = { archivos_generados };
        return salida;
      }
      case "crear_tipo_relacion": {
        const input = payload.input as CrearTipoRelacionInput;
        const nuevoId = nextTipoRelacionId++;
        const nuevo: TipoRelacion = {
          id: nuevoId,
          nombre: input.nombre.trim(),
          categoria_origen_id: input.categoria_origen_id,
          categoria_destino_id: input.categoria_destino_id,
          cardinalidad: input.cardinalidad,
          guardar_historial: input.guardar_historial,
        };
        mockTiposRelacion = [nuevo, ...mockTiposRelacion];
        return nuevoId;
      }

      case "actualizar_tipo_relacion": {
        const input = payload.input as ActualizarTipoRelacionInput;
        const idx = mockTiposRelacion.findIndex((t) => t.id === input.id);
        if (idx === -1) {
          throw {
            code: "NotFound",
            message: `No existe el tipo de relación #${input.id}.`,
          };
        }

        const actual = mockTiposRelacion[idx]!;
        mockTiposRelacion[idx] = {
          ...actual,
          nombre: input.nombre.trim(),
          cardinalidad: input.cardinalidad,
          guardar_historial: input.guardar_historial,
        };
        return null;
      }

      case "eliminar_tipo_relacion": {
        const existe = mockTiposRelacion.some((t) => t.id === payload.id);
        if (!existe) {
          throw {
            code: "NotFound",
            message: `El tipo de relación #${payload.id} no existe.`,
          };
        }

        mockTiposRelacion = mockTiposRelacion.filter(
          (t) => t.id !== payload.id,
        );
        return null;
      }
      case "obtener_relaciones": {
        const input = payload.input as FiltrarRelacionesInput_Deserialize;
        return mockRelaciones.filter((r) => {
          if (
            input.registro_id != null &&
            r.origen_id !== input.registro_id &&
            r.destino_id !== input.registro_id
          ) {
            return false;
          }
          if (
            input.tipo_relacion_id != null &&
            r.tipo_relacion_id !== input.tipo_relacion_id
          ) {
            return false;
          }
          return true;
        });
      }

      case "crear_relacion": {
        const input = payload.input as CrearRelacionInput;
        const duplicada = mockRelaciones.some(
          (r) =>
            r.tipo_relacion_id === input.tipo_relacion_id &&
            r.origen_id === input.origen_id &&
            r.destino_id === input.destino_id,
        );
        if (duplicada) {
          throw {
            code: "Validation",
            message: "Esta relación ya existe.",
          };
        }
        const creada: Relacion = {
          id: nextRelacionId++,
          tipo_relacion_id: input.tipo_relacion_id,
          origen_id: input.origen_id,
          destino_id: input.destino_id,
          fecha_hora_creacion: ahoraIso(),
        };
        mockRelaciones = [creada, ...mockRelaciones];
        return { ...creada };
      }

      case "eliminar_relacion": {
        mockRelaciones = mockRelaciones.filter((r) => r.id !== payload.id);
        return null;
      }

      default:
        throw { code: "NotFound", message: `Comando no mockeado: ${cmd}` };
    }
  });
}
