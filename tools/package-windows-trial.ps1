# Packages the current optimized executable and reference resources, optionally with full content.
# Build first: npm run tauri -- build --no-bundle
# Without either catalogue option, the trial starts from 11 definitions on a new Windows profile.
[CmdletBinding()]
param(
    [string]$CatalogueDatabase,
    # Use the complete catalogue committed in distribution/catalogue.
    [switch]$BundledCatalogue
)

$ErrorActionPreference = 'Stop'
$taskExportDatabase = -not [string]::IsNullOrWhiteSpace($CatalogueDatabase)
if ($BundledCatalogue -and $taskExportDatabase) {
    throw 'Choose either BundledCatalogue or CatalogueDatabase.'
}
$taskRepoRoot = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
$taskRepoPrefix = $taskRepoRoot.TrimEnd('\') + '\'
$taskExecutable = Join-Path $taskRepoRoot 'target/release/unlimited-ninja-desktop.exe'
if (-not (Test-Path -LiteralPath $taskExecutable -PathType Leaf)) {
    throw 'Build the optimized executable before packaging.'
}
$taskBinary = [IO.File]::ReadAllBytes($taskExecutable)
$taskPeOffset = [BitConverter]::ToInt32($taskBinary, 0x3c)
if ([BitConverter]::ToUInt16($taskBinary, $taskPeOffset + 4) -ne 0x8664) {
    throw 'This package is for Windows x64; the executable is not x64.'
}
$taskConfig = Get-Content -LiteralPath (Join-Path $taskRepoRoot 'src-tauri/tauri.conf.json') -Raw -Encoding UTF8 | ConvertFrom-Json
$taskAssets = Get-Content -LiteralPath (Join-Path $taskRepoRoot 'data/assets.json') -Raw -Encoding UTF8 | ConvertFrom-Json
# The full distribution is exported from the selected database above the reference assets.
$taskResources = @($taskConfig.bundle.resources.PSObject.Properties | Where-Object Name -ne '../distribution/catalogue')
$taskExpectedResources = @($taskAssets.assets | ForEach-Object { 'assets/' + $_.relative_path })
$taskActualResources = @($taskResources | ForEach-Object { $_.Value })
if (@(Compare-Object $taskExpectedResources $taskActualResources).Count -ne 0) {
    throw 'The resource list does not match the embedded catalogue.'
}
$taskFullCatalogue = $BundledCatalogue -or $taskExportDatabase
$taskLabel = if ($BundledCatalogue) {
    "UnlimitedNinja-Windows-x64-$($taskConfig.version)-"
} elseif ($taskExportDatabase) {
    'UnlimitedNinja-CATALOGO-COMPLETO-Windows-x64-'
} else {
    'UnlimitedNinja-Windows-x64-Catalogue-Test-'
}
$taskTag = $taskLabel + (Get-Date -Format 'yyyyMMdd-HHmmss') + '-' + [guid]::NewGuid().ToString('N').Substring(0, 6)
$taskOutputRoot = Join-Path $taskRepoRoot ('target/distribution/' + $taskTag)
$taskBundle = Join-Path $taskOutputRoot 'UnlimitedNinja'
[IO.Directory]::CreateDirectory($taskOutputRoot) | Out-Null
if ($BundledCatalogue) {
    [IO.Directory]::CreateDirectory($taskBundle) | Out-Null
    Get-ChildItem -LiteralPath (Join-Path $taskRepoRoot 'distribution/catalogue') | ForEach-Object {
        Copy-Item -LiteralPath $_.FullName -Destination $taskBundle -Recurse
    }
} elseif ($taskExportDatabase) {
    $taskExporter = Join-Path $taskRepoRoot 'target/release/persistence.exe'
    if (-not (Test-Path -LiteralPath $taskExporter -PathType Leaf)) {
        throw 'Build the exporter first: cargo build -p persistence --release --offline'
    }
    & $taskExporter export-distribution $CatalogueDatabase $taskBundle (Join-Path $taskRepoRoot 'assets')
    if ($LASTEXITCODE -ne 0) { throw 'Catalogue export failed; no ZIP created.' }
} else {
    [IO.Directory]::CreateDirectory($taskBundle) | Out-Null
}
$taskBundlePrefix = [IO.Path]::GetFullPath($taskBundle).TrimEnd('\') + '\'
Copy-Item -LiteralPath $taskExecutable -Destination (Join-Path $taskBundle 'unlimited-ninja-desktop.exe')
Copy-Item -LiteralPath (Join-Path $taskRepoRoot 'LICENSE') -Destination $taskBundle
foreach ($taskResource in $taskResources) {
    $taskSource = [IO.Path]::GetFullPath((Join-Path (Join-Path $taskRepoRoot 'src-tauri') $taskResource.Name))
    $taskDestination = [IO.Path]::GetFullPath((Join-Path $taskBundle $taskResource.Value))
    if (-not $taskSource.StartsWith($taskRepoPrefix, [StringComparison]::OrdinalIgnoreCase) -or
        -not $taskDestination.StartsWith($taskBundlePrefix, [StringComparison]::OrdinalIgnoreCase)) {
        throw 'A resource path escapes the repository or output folder.'
    }
    [IO.Directory]::CreateDirectory((Split-Path -Parent $taskDestination)) | Out-Null
    Copy-Item -LiteralPath $taskSource -Destination $taskDestination
}
$taskInstructions = @'
UNLIMITED NINJA - PRUEBA EN OTRO ORDENADOR / LAPTOP TEST

ESPANOL
1. Copia este ZIP y tu archivo .uncatalogue al portatil Windows de 64 bits.
2. Extrae todo el ZIP. Conserva la carpeta assets junto al ejecutable.
3. Abre UnlimitedNinja/unlimited-ninja-desktop.exe desde la carpeta extraida.
4. En un perfil de Windows sin datos previos de esta aplicacion, empieza con
   11 definiciones: 4 ninjas, 3 sets de equipos y 4 sets de accesorios.
   Es la aplicacion actual completa; el catalogo inicial es reducido para esta prueba.
5. Manage Game Data > Updates > Import update, o
   Gestionar datos del juego > Actualizaciones > Importar actualizacion.
   Selecciona el archivo .uncatalogue que exportaste desde el ordenador original.
6. Revisa la comparacion, activa la edicion y pulsa Apply update / Aplicar actualizacion.
   Confirma y espera a que termine. Comprueba las entradas y sus imagenes.
7. Cierra y vuelve a abrir la aplicacion: el catalogo importado debe seguir disponible.
   Opcional: exportalo desde el portatil a otro .uncatalogue para comprobar el intercambio.

El paso del portatil es IMPORTAR el archivo original. Exportar sirve para guardar
su catalogo en otro archivo y compartirlo o devolverlo al ordenador original.
Los datos importados se guardan en AppData del usuario de Windows, fuera de este ZIP.
Esta carpeta transporta la aplicacion y sus recursos iniciales, no tus builds,
colecciones, preferencias ni el catalogo completo. Si ya habia un catalogo en
ese perfil de Windows, se utiliza; descomprimir otra copia no lo reinicia.
No borres AppData para probar: usa un ordenador/perfil sin datos previos.

ENGLISH
Copy this ZIP and your exported .uncatalogue file to a 64-bit Windows laptop.
Extract the entire ZIP and keep assets beside unlimited-ninja-desktop.exe.
Launch the executable from the extracted UnlimitedNinja folder. A Windows profile
without prior app data starts with 11 definitions; all current application features
are included. Open Manage Game Data > Updates > Import update, select your file,
review the comparison, enable editing, apply and confirm. Check the entries and images,
then close and reopen to check persistence. Export is optional for sending data back.
Imported data lives in the Windows user's AppData. Extracting a new application copy
does not reset an existing catalogue. Personal builds and Collections are not included.

WEBVIEW2
La interfaz requiere Microsoft Edge WebView2 Runtime; este ZIP no incluye su instalador.
The interface requires Microsoft Edge WebView2 Runtime; its installer is not in this ZIP.
Si falta / If missing, download it from Microsoft's official page:
https://developer.microsoft.com/en-us/microsoft-edge/webview2/

Build details and file hashes: package-manifest.json.
'@
[IO.File]::WriteAllText((Join-Path $taskBundle 'LEEME-README.txt'), $taskInstructions)
$taskDefinitions = 11
$taskCatalogueMedia = $taskResources.Count
if ($taskFullCatalogue) {
    $taskCatalogue = Get-Content -LiteralPath (Join-Path $taskBundle 'bundled-catalogue.json') -Raw -Encoding UTF8 | ConvertFrom-Json
    $taskDefinitions = @($taskCatalogue.content_files).Count
    $taskFullAssets = Get-Content -LiteralPath (Join-Path $taskBundle 'catalogue-assets.json') -Raw -Encoding UTF8 | ConvertFrom-Json
    $taskCatalogueMedia = @($taskFullAssets.assets).Count
    $taskInstructions = @"
UNLIMITED NINJA - CATALOGO COMPLETO PARA DISTRIBUIR / FULL CATALOGUE DISTRIBUTION

ESPANOL
1. Extrae todo el ZIP en un ordenador Windows de 64 bits.
2. Abre UnlimitedNinja/unlimited-ninja-desktop.exe. Conserva toda la carpeta junto al ejecutable.
3. En un perfil de Windows sin datos previos de esta aplicacion, el primer arranque carga
   automaticamente el catalogo completo: $taskDefinitions definiciones y $taskCatalogueMedia recursos.
   Ese primer arranque puede tardar mas mientras comprueba los datos e imagenes.
4. Puedes usar la aplicacion directamente. No necesitas importar otro archivo de catalogo.
5. Cierra y vuelve a abrir para comprobar que conserva los datos.

Si ya existia un catalogo en tu perfil, se conserva. Para incorporar el catalogo de otra
persona utiliza Manage Game Data > Updates > Import update con su archivo .uncatalogue.
Esta distribucion no incluye builds, colecciones, preferencias ni bases de datos personales.
Tus datos se guardan en AppData de tu usuario de Windows. Para futuras actualizaciones
de catalogo, revisa y aplica el .uncatalogue recibido desde Actualizaciones.

ENGLISH
Extract the entire ZIP on 64-bit Windows and launch UnlimitedNinja/unlimited-ninja-desktop.exe.
Keep the entire extracted folder. On a Windows profile without prior app data, first launch
automatically initializes the full catalogue: $taskDefinitions definitions and $taskCatalogueMedia media records.
First launch can take longer while checking content and images. No separate import is needed.
Close and reopen to check persistence. Existing profiles keep their catalogue and personal data;
use Manage Game Data > Updates > Import update with a shared .uncatalogue to update them.
Personal builds, Collections, preferences and databases are not included in this distribution.

WEBVIEW2
La interfaz requiere Microsoft Edge WebView2 Runtime; este ZIP no incluye su instalador.
The interface requires Microsoft Edge WebView2 Runtime; its installer is not in this ZIP.
Si falta / If missing, download it from Microsoft's official page:
https://developer.microsoft.com/en-us/microsoft-edge/webview2/

Build details and file hashes: package-manifest.json.
"@
    [IO.File]::WriteAllText((Join-Path $taskBundle 'LEEME-README.txt'), $taskInstructions)
}
$taskFiles = @(Get-ChildItem -LiteralPath $taskBundle -File -Recurse | Sort-Object FullName | ForEach-Object {
    [ordered]@{
        path = $_.FullName.Substring($taskBundlePrefix.Length).Replace('\', '/')
        bytes = $_.Length
        sha256 = (Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
    }
})
$taskManifest = [ordered]@{
    purpose = $(if ($taskFullCatalogue) { 'Full catalogue distribution; initializes new profiles' } else { 'Laptop catalogue import trial; full application with reference catalogue' })
    application_version = $taskConfig.version
    created_utc = [DateTime]::UtcNow.ToString('o')
    architecture = 'windows-x64'
    initial_definitions = $taskDefinitions
    catalogue_media_records = $taskCatalogueMedia
    reference_media_files = $taskResources.Count
    personal_data_included = $false
    files = $taskFiles
}
[IO.File]::WriteAllText((Join-Path $taskBundle 'package-manifest.json'), ($taskManifest | ConvertTo-Json -Depth 6))
$taskZip = Join-Path $taskOutputRoot ($taskTag + '.zip')
Add-Type -AssemblyName System.IO.Compression.FileSystem
[IO.Compression.ZipFile]::CreateFromDirectory($taskBundle, $taskZip, [IO.Compression.CompressionLevel]::Optimal, $true)
$taskZipHash = (Get-FileHash -LiteralPath $taskZip -Algorithm SHA256).Hash.ToLowerInvariant()
[IO.File]::WriteAllText(($taskZip + '.sha256'), ($taskZipHash + '  ' + [IO.Path]::GetFileName($taskZip) + "`n"))
Write-Output ([ordered]@{ zip = $taskZip; bundle = $taskBundle; bytes = (Get-Item -LiteralPath $taskZip).Length; sha256 = $taskZipHash; reference_media_files = $taskResources.Count } | ConvertTo-Json)
