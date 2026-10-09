# Hito B: Control en Mechanical Impact — cierre

2026-10-10. El usuario ha aceptado la revisión manual y ha autorizado el cierre y commit.
No se inicia otro hito ni se recalibran las políticas aprobadas.

## Resultado final

Los cinco perfiles comparten Mechanical Impact: Tanking, Damage, Anti-Control, CC Application
(B v6) y CC Boost (B v8 unificado). El selector original Minor+/Moderate+/High+/Very High+
controla todos los perfiles, sin overrides ocultos ni «Minimums by profile». Las tarjetas y
Por qué usan las etiquetas, colores y componentes originales de bandas. Match All/K-of-N,
ordenación, etapas, referencias MAX y consultas mixtas se conservan; Layer afecta solamente
Tanking/Damage y los ámbitos CC siguen siendo Self/otros aliados compatibles.

Rust utiliza las 93 aplicaciones declarativas del Hito A y testigos coherentes por habilidad,
variante, etapa y naturaleza. AND, grupos OR completos, DIRECT y procs conservan sus reglas.
No se simulan batallas ni se suman tasas, Agility y Speed incompatibles. Boost tiene una única
referencia comparativa y evidencia CONFIRMED/CONDITIONAL/NO/UNKNOWN separada del mínimo.
Los datos, Intake e identidades del Hito A no cambian. Current Profiles permanece intacto.

## Validación aceptada

- Paridad Rust/oráculos Python: 47 aplicadores y 34 potenciadores MAX; BASE/CURRENT utilizan
  la referencia MAX. Tolerancia 1e-8; pruebas de evolución, empates y contextos sintéticos.
- Integración: workspace Rust 1.028 pruebas aprobadas, 28 ignoradas preexistentes; últimas
  suites afectadas 27 aprobadas; Tauri 58; frontend 618; Python 50. Clippy, formatos,
  TypeScript/Vite y build DEBUG aprobados. Son verificaciones de integración previas al cierre.
- Corrección final: 20 pruebas frontend, una prueba Rust sobre el paquete real,
  Clippy application/lib, formatos focalizados, TypeScript/Vite y WebView2 real EN/ES.
- Catálogo completo MAX: Application Moderate+ 32, High+ 18, Very High+ 7 (2 Exceptional,
  5 Very High), Minor+ 47. Boost Very High+ 0. Tanking Very High+ 12.
- Damage + Application Very High+, Match All: 0; K=1: 16. Requests discovery/Why sin overrides,
  cambio de perfiles sin mínimos ocultos y colores computados iguales a la leyenda original.
- Catálogo y perfiles personales conservados. Revisión manual final aceptada por el usuario.

La comprobación de cierre exporta el contenido exacto del index a un directorio temporal y
valida TypeScript y Vite (233 módulos) y 28 pruebas frontend focalizadas: todo aprobado sin las traducciones pendientes. Vite conserva el aviso informativo del bundle principal superior a 500 kB.
El commit excluye el helper de idioma aún no aprobado: MechanicalDiscovery mantiene en el
index su estado de errores anterior; la adaptación de idioma correspondiente queda en el
working tree. Esto no cambia el selector, las políticas ni las capacidades CC.

## Revisión aislada y límites

`Revisar-Control-Hito-B.cmd` prepara un perfil temporal con la build validada en
`src-tauri/target/control-common-minimum-review/debug/unlimited-ninja-desktop.exe`.
SHA-256: `8eacedaa0c50d0806bdc847ef95199cf89fd32a01801b3ba1d51ee90ff285464`.
El launcher evita el perfil habitual. El ejecutable validado contiene la presentación EN/ES
pendiente del workspace; esos cambios generales de idioma se revisan y cierran por separado.

El primer cálculo de referencias y explicaciones complejas puede tardar más que consultas
posteriores en DEBUG; no se altera la matemática para reducirlo. El Score es comparativo,
no una probabilidad final de CC, velocidad calculada o predicción de victoria.

Se conservan sin incorporar las traducciones generales EN/ES, su informe y sus notas de
continuidad compartidas. Ejecutables, assets copiados de build, perfiles SQLite, capturas,
logs de diagnóstico y scratchpad quedan fuera del commit. Las herramientas de revisión,
pruebas y el fixture versionado del oráculo sí forman parte del hito.

Contrato vigente: [documento 48](../48-mechanical-cc-components.md).
Corrección final: [mínimo común](2026-10-09-mechanical-impact-minimo-comun-correccion.md).
Commit de cierre: `feat(strategy): close adaptive CC profiles in Mechanical Impact`
(resolver el hash con Git).
