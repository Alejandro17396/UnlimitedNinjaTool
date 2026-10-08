<# Hito A manual review. Every default run creates a NEW profile in this workspace.
   Never pass the normal AppData profile to this script. No persistent environment changes. #>
[CmdletBinding()]
param(
    [switch]$PrepareOnly,
    [string]$ReopenProfile
)
$ErrorActionPreference = 'Stop'
$workspace = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
$reviewRoot = Join-Path $workspace 'target\cc-manual-review'
$executable = Join-Path $workspace 'src-tauri\target\mechanical-review\debug\unlimited-ninja-desktop.exe'
$diagnostic = Join-Path $workspace 'target\debug\examples\cc_review.exe'
$package = Join-Path $workspace 'data\intake\package'
if (!(Test-Path -LiteralPath $executable -PathType Leaf)) {
    throw "Missing debug mechanical-review executable: $executable"
}
if ($ReopenProfile) {
    $profile = [IO.Path]::GetFullPath($ReopenProfile)
    if (![string]::Equals([IO.Path]::GetDirectoryName($profile), $reviewRoot, [StringComparison]::OrdinalIgnoreCase)) {
        throw 'Only profiles directly inside target\cc-manual-review can be reopened.'
    }
    $marker = Get-Content -LiteralPath (Join-Path $profile 'review-profile.json') -Raw | ConvertFrom-Json
    if ($marker.kind -ne 'CC_HITO_A_ISOLATED_REVIEW' -or $marker.profile -ne $profile) {
        throw 'Invalid isolated review profile marker.'
    }
    if (!(Test-Path -LiteralPath (Join-Path $profile 'catalogue.sqlite') -PathType Leaf)) {
        throw 'Prepared catalogue is missing.'
    }
    if ((Get-FileHash -LiteralPath $executable -Algorithm SHA256).Hash -ne $marker.executable_sha256) {
        throw 'The review executable changed. Prepare a new profile to review the new build.'
    }
} else {
    if (!(Test-Path -LiteralPath $diagnostic -PathType Leaf)) {
        throw 'Compile the diagnostic first: cargo build -p persistence --example cc_review'
    }
    $id = (Get-Date -Format 'yyyyMMdd-HHmmss') + '-' + [guid]::NewGuid().ToString('N')
    $profile = Join-Path $reviewRoot $id
    if (Test-Path -LiteralPath $profile) { throw 'Profile already exists; refusing to replace it.' }
    New-Item -ItemType Directory -Path $profile | Out-Null
    $output = Join-Path $profile 'diagnostic'
    & $diagnostic $package (Join-Path $profile 'catalogue.sqlite') $output --prepare
    if ($LASTEXITCODE -ne 0) { throw 'Preparation failed; no application was launched.' }
    $markerJson = [ordered]@{
        kind = 'CC_HITO_A_ISOLATED_REVIEW'
        profile = $profile
        created_at = (Get-Date).ToString('o')
        executable = $executable
        executable_sha256 = (Get-FileHash -LiteralPath $executable -Algorithm SHA256).Hash
        diagnostic_sha256 = (Get-FileHash -LiteralPath $diagnostic -Algorithm SHA256).Hash
        package_integrity_sha256 = (Get-FileHash -LiteralPath (Join-Path $package 'integrity.json') -Algorithm SHA256).Hash
    } | ConvertTo-Json
    [IO.File]::WriteAllText((Join-Path $profile 'review-profile.json'), $markerJson)
    $command = '@echo off' + "`r`n" + 'powershell.exe -NoProfile -ExecutionPolicy Bypass -File "' + $PSCommandPath + '" -ReopenProfile "' + $profile + '"' + "`r`n"
    [IO.File]::WriteAllText((Join-Path $profile 'open-review.cmd'), $command)
}
Write-Host "Isolated review profile: $profile"
Write-Host "Diagnostic: $(Join-Path $profile 'diagnostic\cc-diagnostic.md')"
if ($PrepareOnly) { return }

# Per-child environment only. This is a DEBUG executable: the app supports this override.
# Separate WebView2 storage also isolates language and other browser preferences.
$launch = New-Object System.Diagnostics.ProcessStartInfo
$launch.FileName = $executable
$launch.WorkingDirectory = $workspace
$launch.UseShellExecute = $false
$launch.EnvironmentVariables['UNLIMITED_NINJA_TEST_DATA_DIR'] = $profile
$launch.EnvironmentVariables['WEBVIEW2_USER_DATA_FOLDER'] = Join-Path $profile 'webview'
$launch.EnvironmentVariables.Remove('WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS')
$child = [System.Diagnostics.Process]::Start($launch)
Write-Host "Review application started (PID $($child.Id)). Your usual application can remain open."
