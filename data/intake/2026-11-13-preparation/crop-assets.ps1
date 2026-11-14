$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$batchRoot = $PSScriptRoot
$plan = Get-Content -LiteralPath (Join-Path $batchRoot 'crop-plan.json') -Raw | ConvertFrom-Json
$records = @()

foreach ($item in $plan.crops) {
    $sourcePath = Join-Path $batchRoot $item.source
    $outputPath = Join-Path $batchRoot $item.output
    New-Item -ItemType Directory -Force -Path (Split-Path $outputPath -Parent) | Out-Null
    $original = [System.Drawing.Bitmap]::new($sourcePath)
    try {
        $box = $item.box
        $rect = [System.Drawing.Rectangle]::new($box.left, $box.top, $box.width, $box.height)
        if ($rect.Left -lt 0 -or $rect.Top -lt 0 -or $rect.Right -gt $original.Width -or $rect.Bottom -gt $original.Height) {
            throw "Crop outside source: $($item.output)"
        }
        $cropped = $original.Clone($rect, $original.PixelFormat)
        try { $cropped.Save($outputPath, [System.Drawing.Imaging.ImageFormat]::Png) }
        finally { $cropped.Dispose() }
        $saved = [System.Drawing.Bitmap]::new($outputPath)
        try {
            for ($cy = 0; $cy -lt $box.height; $cy++) {
                for ($cx = 0; $cx -lt $box.width; $cx++) {
                    if ($saved.GetPixel($cx,$cy).ToArgb() -ne $original.GetPixel($cx+$box.left,$cy+$box.top).ToArgb()) {
                        throw "Pixel mismatch: $($item.output) at $cx,$cy"
                    }
                }
            }
        } finally { $saved.Dispose() }
        $records += [ordered]@{
            source = $item.source
            source_sha256 = (Get-FileHash -LiteralPath $sourcePath -Algorithm SHA256).Hash.ToLowerInvariant()
            source_dimensions = @{ width = $original.Width; height = $original.Height }
            output = $item.output
            identity = $item.identity
            bounding_box = $item.box
            assignment_note = $item.assignment_note
            output_sha256 = (Get-FileHash -LiteralPath $outputPath -Algorithm SHA256).Hash.ToLowerInvariant()
            pixel_preservation_verified = $true
        }
    } finally { $original.Dispose() }
}

$provenance = [ordered]@{
    operation = 'LOSSLESS_PIXEL_CROP'
    capture_date = '2026-11-13'
    coordinate_system = $plan.coordinate_system
    frame_preserved = $true
    resized = $false
    background_removed = $false
    assets = $records
}
$provenance | ConvertTo-Json -Depth 12 | Set-Content -LiteralPath (Join-Path $batchRoot 'CROP-PROVENANCE.json') -Encoding utf8

# Review sheet only: native-size crops, with separate labels. Individual assets are not resized.
$rows = @(
    @{label='Ninjas'; prefix='ninjas/'},
    @{label='Legendary Equipment BASE'; prefix='equipment/legendary/assets/pieces/BASE/'},
    @{label='Legendary Equipment R2'; prefix='equipment/legendary/assets/pieces/R2/'},
    @{label='Legendary Accessories BASE'; prefix='accessories/legendary/assets/pieces/BASE/'},
    @{label='Legendary Accessories R1'; prefix='accessories/legendary/assets/pieces/R1/'},
    @{label='Warlord Equipment SOURCE'; prefix='equipment/warlord/assets/pieces/SOURCE/'},
    @{label='Warlord Accessories BASE (in-game video)'; prefix='accessories/warlord/assets/pieces/BASE/'},
    @{label='Warlord Accessories R1'; prefix='accessories/warlord/assets/pieces/R1/'},
    @{label='Warlord Accessories R2'; prefix='accessories/warlord/assets/pieces/R2/'}
)
$sheet = [System.Drawing.Bitmap]::new(1040, ($rows.Count*145))
$canvas = [System.Drawing.Graphics]::FromImage($sheet)
$font = [System.Drawing.Font]::new('Arial', 10)
$heading = [System.Drawing.Font]::new('Arial', 11, [System.Drawing.FontStyle]::Bold)
try {
    $canvas.Clear([System.Drawing.Color]::FromArgb(245,245,245))
    $rowIndex=0
    foreach ($row in $rows) {
        $top=$rowIndex*145
        $canvas.DrawString($row.label,$heading,[System.Drawing.Brushes]::Black,4,$top)
        $column=0
        foreach ($item in ($records | Where-Object { $_.output.StartsWith($row.prefix) })) {
            $picture=[System.Drawing.Bitmap]::new((Join-Path $batchRoot $item.output))
            try { $canvas.DrawImageUnscaled($picture,$column*130+10,$top+24) }
            finally { $picture.Dispose() }
            $label=if ($rowIndex -eq 0) { ($item.output -split '/')[2] } else { $item.identity }
            $canvas.DrawString($label,$font,[System.Drawing.Brushes]::Black,$column*130+4,$top+117)
            $column++
        }
        $rowIndex++
    }
    $sheet.Save((Join-Path $batchRoot 'asset-review.png'),[System.Drawing.Imaging.ImageFormat]::Png)
} finally { $heading.Dispose(); $font.Dispose(); $canvas.Dispose(); $sheet.Dispose() }

$media = @()
foreach ($file in Get-ChildItem -LiteralPath $batchRoot -Recurse -File -Filter '*.gif') {
    $gif = [System.Drawing.Image]::FromFile($file.FullName)
    try {
        $dimension=[System.Drawing.Imaging.FrameDimension]::new($gif.FrameDimensionsList[0])
        $media += @{path=[System.IO.Path]::GetRelativePath($batchRoot,$file.FullName).Replace('\','/');
                    width=$gif.Width; height=$gif.Height; frames=$gif.GetFrameCount($dimension);
                    bytes=$file.Length; sha256=(Get-FileHash -LiteralPath $file.FullName -Algorithm SHA256).Hash.ToLowerInvariant()}
    } finally { $gif.Dispose() }
}
@{ gifs=$media; crops_verified=$records.Count } | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath (Join-Path $batchRoot 'media-verification.json') -Encoding utf8
"Created and pixel-verified $($records.Count) crops; checked $($media.Count) animated GIFs."
