# Guías de uso de Unlimited Ninja

Primera edición: **10 de octubre de 2026**, aplicación **0.1.0**.

Las ediciones española e inglesa tienen 31 páginas cada una, un índice navegable,
24 capturas y un recorrido por biblioteca, constructores, generadores, gestión de
datos y laboratorio. Cada edición utiliza capturas de la interfaz en su idioma.

Las fuentes se conservan en [`full-guide/`](full-guide/):

- `content.py`: texto bilingüe, orden de apartados y referencias a capturas.
- `screens/`: las 48 capturas reales utilizadas, en español e inglés.
- `build_guides.py`: maquetación A4, fuentes, índice, enlaces y marcadores.
- `check_guides.py`: comprobaciones de estructura y hojas de revisión visual.
- `verification.json`: registro de la revisión de la primera edición.

Los PDFs son archivos generados y quedan fuera de Git en `output/pdf/`.
Pueden adjuntarse a una publicación de la aplicación para distribuirlos.
Las fuentes de esta edición no necesitan una sesión abierta de la aplicación.
Para documentar pantallas nuevas, sustituye las capturas correspondientes en ambos
idiomas y actualiza el texto antes de regenerar.

## Generar los PDFs

Requisitos: Python con `reportlab`, `Pillow` y `pypdf`. El generador utiliza las
fuentes Arial instaladas en `C:/Windows/Fonts`, por lo que está preparado para Windows.
En Codex pueden utilizarse las dependencias del runtime integrado.

Desde la raíz del repositorio:

```powershell
python docs/guides/full-guide/build_guides.py
```

Se generan `Unlimited-Ninja-Guia-ES.pdf` y `Unlimited-Ninja-User-Guide-EN.pdf`
en `output/pdf/`. Las métricas de maquetación se escriben en
`tmp/pdfs/full-guide/`, fuera de Git.

## Revisar una edición

Para comprobar los PDFs y las capturas sin renderizar:

```powershell
python docs/guides/full-guide/check_guides.py --text-only
```

Esta comprobación no sustituye a la revisión visual. Para preparar las páginas
con Poppler y comprobarlas:

```powershell
New-Item -ItemType Directory -Force tmp/pdfs/full-guide/render-es, tmp/pdfs/full-guide/render-en | Out-Null
pdftoppm -r 90 -png output/pdf/Unlimited-Ninja-Guia-ES.pdf tmp/pdfs/full-guide/render-es/page
pdftoppm -r 90 -png output/pdf/Unlimited-Ninja-User-Guide-EN.pdf tmp/pdfs/full-guide/render-en/page
python docs/guides/full-guide/check_guides.py
```

Revisa todas las páginas, el idioma de cada captura y la legibilidad antes de
distribuir una edición. Las hojas de revisión y los renders quedan en
`tmp/pdfs/full-guide/` y pueden eliminarse al terminar.

El registro `verification.json` corresponde a la edición indicada; actualízalo
solo después de completar la revisión de una nueva versión.
Si se generan PDFs desde Codex, aplica primero el marcador de creación indicado
por el skill PDF y sigue su flujo de revisión.
