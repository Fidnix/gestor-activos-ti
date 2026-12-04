PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS "Categorias" (
	"id" INTEGER NOT NULL,
	"icono" TEXT NOT NULL,
	"nombre" TEXT NOT NULL,
	"tipo" TEXT NOT NULL CHECK(tipo IN ('P', 'C')),
	"registrar_fechas" INTEGER NOT NULL DEFAULT 0 CHECK(registrar_fechas IN (0, 1)),
	PRIMARY KEY("id")
);

CREATE TABLE IF NOT EXISTS "Formularios_Campos" (
	"id" INTEGER NOT NULL,
	"orden_tabla" INTEGER NOT NULL,
	"entidad_id" INTEGER NOT NULL,
	"nombre_campo" TEXT NOT NULL,
  -- T: Texto, A: Área de texto, I: Entero, F: Decimal, C: Moneda,
	-- D: Fecha, H: Hora, S: Selección única, M: Selección múltiple, B: Booleano
  "tipo_input" TEXT NOT NULL CHECK ("tipo_input" IN ('T', 'A', 'I', 'F', 'C', 'D', 'H', 'S', 'M', 'B')),
	"es_obligatorio" INTEGER NOT NULL DEFAULT 0 CHECK(es_obligatorio IN (0,1)),
	"valor_defecto" TEXT,
	"help_tool" TEXT,
	"descripcion" TEXT,
  -- Solo para T (Texto)
	"regexp_formato" TEXT,
  -- Solo para S (Select) y M (MultiSelect) -> JSON: [{"label": "...", "value": "..."}]
	"opciones" TEXT CHECK(json_valid(opciones)),
  "auto_opciones" INTEGER NOT NULL DEFAULT 0 CHECK("auto_opciones" IN (0, 1)),
  -- Solo para I (Entero) y F (Decimal)
	"unidades" TEXT,
  -- Solo para C (Moneda) -> Código ISO 4217 de 3 letras (ej. PEN, USD, EUR)
	"currency" TEXT CHECK (length("currency") = 3),
	-- Solo para D (Fecha)
	"auto_date" INTEGER NOT NULL DEFAULT 0 CHECK ("auto_date" IN (0, 1)),
	-- Solo para H (Hora)
	"auto_time" INTEGER NOT NULL DEFAULT 0 CHECK ("auto_time" IN (0, 1)),
	PRIMARY KEY("id"),
	FOREIGN KEY ("entidad_id") REFERENCES "Categorias"("id")
	ON UPDATE NO ACTION ON DELETE CASCADE
);
CREATE INDEX IF NOT EXISTS "Formularios_Campos_index_0"
ON "Formularios_Campos" ("entidad_id");

CREATE TABLE IF NOT EXISTS "Formatos_Exportacion" (
	"id" INTEGER NOT NULL,
	"nombre" TEXT NOT NULL,
  -- docx, xlsx (requieren plantilla física) | csv, json (sin plantilla)
  "tipo_formato" TEXT NOT NULL CHECK ("tipo_formato" IN ('docx', 'xlsx', 'csv', 'json')),
  "nombre_formato" TEXT NOT NULL,
	"ruta_archivo" TEXT,
	"consulta_sql" TEXT NOT NULL,
	"mapeo_parametros" TEXT NOT NULL CHECK(json_valid(mapeo_parametros)),
	"mapeo_etiquetas" TEXT NOT NULL CHECK(json_valid(mapeo_etiquetas)),
	"generar_multiples_archivos" INTEGER NOT NULL DEFAULT 0 CHECK(generar_multiples_archivos IN (0,1)),
	PRIMARY KEY("id"),
  CHECK (
		("tipo_formato" IN ('docx', 'xlsx') AND "ruta_archivo" IS NOT NULL)
		OR ("tipo_formato" IN ('csv', 'json') AND "ruta_archivo" IS NULL)
	)
);

CREATE TABLE IF NOT EXISTS "Tipos_Relacion" (
	"id" INTEGER NOT NULL,
	"nombre" TEXT NOT NULL,
	"categoria_origen_id" INTEGER NOT NULL,
	"categoria_destino_id" INTEGER NOT NULL,
	"cardinalidad" TEXT NOT NULL CHECK(cardinalidad IN ('1:1','1:N','N:1','N:M')),
	"guardar_historial" INTEGER NOT NULL DEFAULT 0 CHECK(guardar_historial IN (0,1)),
	PRIMARY KEY("id"),
	FOREIGN KEY ("categoria_origen_id") REFERENCES "Categorias"("id")
	ON UPDATE NO ACTION ON DELETE RESTRICT,
	FOREIGN KEY ("categoria_destino_id") REFERENCES "Categorias"("id")
	ON UPDATE NO ACTION ON DELETE RESTRICT
);
CREATE INDEX IF NOT EXISTS "Tipos_Relacion_index_0"
ON "Tipos_Relacion" ("categoria_origen_id");

CREATE INDEX IF NOT EXISTS "Tipos_Relacion_index_1"
ON "Tipos_Relacion" ("categoria_destino_id");

CREATE TABLE IF NOT EXISTS "Registros" (
	"id" INTEGER NOT NULL,
	"categoria_id" INTEGER NOT NULL,
	"json_values" TEXT NOT NULL CHECK(json_valid(json_values)),
	"fecha_hora_creacion" TEXT NOT NULL,
	"fecha_hora_actualizacion" TEXT NOT NULL,
	PRIMARY KEY("id"),
	FOREIGN KEY ("categoria_id") REFERENCES "Categorias"("id")
	ON UPDATE NO ACTION ON DELETE RESTRICT
);
CREATE INDEX IF NOT EXISTS "Registros_index_0"
ON "Registros" ("categoria_id");

CREATE INDEX IF NOT EXISTS "Registros_index_1"
ON "Registros" ("fecha_hora_creacion");

CREATE TABLE IF NOT EXISTS "Relaciones" (
	"id" INTEGER NOT NULL,
	"tipo_relacion_id" INTEGER NOT NULL,
	"origen_id" INTEGER NOT NULL,
	"destino_id" INTEGER NOT NULL,
	"fecha_hora_creacion" TEXT NOT NULL,
	PRIMARY KEY("id"),
	FOREIGN KEY ("tipo_relacion_id") REFERENCES "Tipos_Relacion"("id")
	ON UPDATE NO ACTION ON DELETE RESTRICT,
	FOREIGN KEY ("origen_id") REFERENCES "Registros"("id")
	ON UPDATE NO ACTION ON DELETE RESTRICT,
	FOREIGN KEY ("destino_id") REFERENCES "Registros"("id")
	ON UPDATE NO ACTION ON DELETE RESTRICT,
  CHECK ("origen_id" != "destino_id"),
	CONSTRAINT "Relaciones_unique_0" UNIQUE ("tipo_relacion_id", "origen_id", "destino_id")
);
CREATE INDEX IF NOT EXISTS "Relaciones_index_0"
ON "Relaciones" ("tipo_relacion_id");

CREATE INDEX IF NOT EXISTS "Relaciones_index_1"
ON "Relaciones" ("origen_id");

CREATE INDEX IF NOT EXISTS "Relaciones_index_2"
ON "Relaciones" ("destino_id");

CREATE TABLE IF NOT EXISTS "Historial_Relaciones" (
	"id" INTEGER NOT NULL,
	"origen_id" INTEGER,
	"destino_id" INTEGER,
	"tipo_relacion_id" INTEGER,
  "fecha_hora_inicio" TEXT NOT NULL,
	"fecha_hora_fin" TEXT, -- NULL mientras la relación siga activa; se llena al desvincular
	PRIMARY KEY("id"),
	FOREIGN KEY ("tipo_relacion_id") REFERENCES "Tipos_Relacion"("id")
	ON UPDATE NO ACTION ON DELETE SET NULL,
	FOREIGN KEY ("origen_id") REFERENCES "Registros"("id")
	ON UPDATE NO ACTION ON DELETE RESTRICT,
	FOREIGN KEY ("destino_id") REFERENCES "Registros"("id")
	ON UPDATE NO ACTION ON DELETE RESTRICT
);

CREATE INDEX IF NOT EXISTS "Historial_Relaciones_index_0"
ON "Historial_Relaciones" ("origen_id");

CREATE INDEX IF NOT EXISTS "Historial_Relaciones_index_1"
ON "Historial_Relaciones" ("destino_id");

CREATE INDEX IF NOT EXISTS "Historial_Relaciones_index_2"
ON "Historial_Relaciones" ("tipo_relacion_id");

CREATE INDEX IF NOT EXISTS "Historial_Relaciones_index_3"
ON "Historial_Relaciones" ("fecha_hora_inicio");
