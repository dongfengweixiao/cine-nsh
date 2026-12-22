# Downloads prebuilt libmpv Windows SDK (shinchiro/mpv-winbuild-cmake) for amd64 or arm64,
# generates an MSVC import library (mpv.lib) from mpv.def or via dumpbin /exports,
# and exports MPV_LIB_DIR, MPV_DLL_NAME, and PATH for GitHub Actions steps.
param(
    [ValidateSet("amd64", "x86_64", "arm64", "aarch64")]
    [string]$Arch = "amd64"
)

Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

$isArm64 = $Arch -in @("arm64", "aarch64")
$assetArch = if ($isArm64) { "aarch64" } else { "x86_64" }
$libMachine = if ($isArm64) { "arm64" } else { "x64" }

$workDir = Join-Path $env:RUNNER_TEMP "mpv-win-sdk-$assetArch"
New-Item -ItemType Directory -Force -Path $workDir | Out-Null

$headers = @{
    "User-Agent" = "cine-nsh-ci"
    "Accept"     = "application/vnd.github+json"
}
if ($env:GH_TOKEN) {
    $headers["Authorization"] = "Bearer $env:GH_TOKEN"
}

Write-Host "Querying latest shinchiro/mpv-winbuild-cmake release for $assetArch..."
$release = Invoke-RestMethod -Uri "https://api.github.com/repos/shinchiro/mpv-winbuild-cmake/releases/latest" -Headers $headers

$primaryPattern = "^mpv-dev-$assetArch-[0-9].*\.7z$"
$fallbackPattern = "^mpv-dev-$assetArch-.*\.7z$"
$asset = $release.assets | Where-Object { $_.name -match $primaryPattern -and $_.name -notmatch 'v3' } | Select-Object -First 1
if (-not $asset) {
    $asset = $release.assets | Where-Object { $_.name -match $fallbackPattern -and $_.name -notmatch 'v3' } | Select-Object -First 1
}
if (-not $asset) {
    $asset = $release.assets | Where-Object { $_.name -match $fallbackPattern } | Select-Object -First 1
}
if (-not $asset) {
    Write-Host "Available assets:"
    $release.assets | Select-Object -ExpandProperty name | Write-Host
    throw "Could not find mpv-dev-$assetArch *.7z asset in shinchiro/mpv-winbuild-cmake latest release."
}

$archivePath = Join-Path $workDir $asset.name
Write-Host "Downloading $($asset.name)..."
Invoke-WebRequest -Uri $asset.browser_download_url -OutFile $archivePath -Headers $headers

$extractDir = Join-Path $workDir "extracted"
New-Item -ItemType Directory -Force -Path $extractDir | Out-Null
& 7z x $archivePath "-o$extractDir" -y | Out-Null
if ($LASTEXITCODE -ne 0) {
    throw "7z extraction failed with exit code $LASTEXITCODE"
}

$dllFile = Get-ChildItem -Path $extractDir -Recurse -Filter "libmpv-2.dll" | Select-Object -First 1
if (-not $dllFile) {
    $dllFile = Get-ChildItem -Path $extractDir -Recurse -Filter "*mpv*.dll" | Select-Object -First 1
}
if (-not $dllFile) {
    Write-Host "Extracted files:"
    Get-ChildItem -Path $extractDir -Recurse | Select-Object -ExpandProperty FullName | Write-Host
    throw "Could not find libmpv DLL inside $($asset.name)"
}

$libDir = Join-Path $workDir "lib"
New-Item -ItemType Directory -Force -Path $libDir | Out-Null

# Copy libmpv-2.dll and any companion runtime DLLs shipped in the archive.
Get-ChildItem -Path $extractDir -Recurse -Filter "*.dll" | ForEach-Object {
    Copy-Item -Path $_.FullName -Destination (Join-Path $libDir $_.Name) -Force
}
$dllDest = Join-Path $libDir $dllFile.Name

# Locate MSVC lib.exe and dumpbin.exe across both x64 and ARM64 Visual Studio hosts via vswhere.
$vswhere = Join-Path ${env:ProgramFiles(x86)} "Microsoft Visual Studio\Installer\vswhere.exe"
$msvcBinDir = $null
if (Test-Path $vswhere) {
    $vsPaths = @(& $vswhere -latest -products * -property installationPath)
    foreach ($vsPath in $vsPaths) {
        if (-not $vsPath) { continue }
        $msvcRoot = Join-Path $vsPath "VC\Tools\MSVC"
        if (-not (Test-Path $msvcRoot)) { continue }
        $preferredPatterns = if ($env:PROCESSOR_ARCHITECTURE -eq "ARM64") {
            @('Hostarm64\\arm64\\lib\.exe$', 'Hostx64\\arm64\\lib\.exe$', 'Hostx64\\x64\\lib\.exe$')
        } else {
            @('Hostx64\\x64\\lib\.exe$', 'Hostx64\\arm64\\lib\.exe$', 'Hostarm64\\arm64\\lib\.exe$')
        }
        $allLibs = @(Get-ChildItem -Path $msvcRoot -Recurse -Filter "lib.exe" -ErrorAction SilentlyContinue)
        foreach ($pat in $preferredPatterns) {
            $match = $allLibs | Where-Object { $_.FullName -match $pat } | Select-Object -First 1
            if ($match) {
                $msvcBinDir = $match.DirectoryName
                break
            }
        }
        if ($msvcBinDir) { break }
    }
}

$libExe = if ($msvcBinDir) { Join-Path $msvcBinDir "lib.exe" } else { (Get-Command lib.exe -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source) }
$dumpbinExe = if ($msvcBinDir) { Join-Path $msvcBinDir "dumpbin.exe" } else { (Get-Command dumpbin.exe -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source) }
if (-not $libExe -or -not (Test-Path $libExe)) {
    throw "Could not locate MSVC lib.exe to generate mpv.lib"
}

$defPath = Join-Path $libDir "mpv.def"
$existingDef = Get-ChildItem -Path $extractDir -Recurse -Filter "*.def" | Select-Object -First 1
if ($existingDef) {
    Write-Host "Using bundled definition file: $($existingDef.Name)"
    Copy-Item -Path $existingDef.FullName -Destination $defPath -Force
} else {
    if (-not $dumpbinExe -or -not (Test-Path $dumpbinExe)) {
        throw "No .def file in archive and dumpbin.exe was not found to extract exports from $($dllFile.Name)"
    }
    Write-Host "Generating mpv.def from $($dllFile.Name) using $dumpbinExe..."
    $dumpOut = & $dumpbinExe /exports $dllDest
    if ($LASTEXITCODE -ne 0) {
        throw "dumpbin /exports failed with exit code $LASTEXITCODE"
    }
    $symbols = @()
    foreach ($line in $dumpOut) {
        if ($line -match '^\s*\d+\s+[0-9A-Fa-f]+\s+[0-9A-Fa-f]+\s+([A-Za-z_][A-Za-z0-9_@?]*)(?:\s|$)') {
            $symbols += $Matches[1]
        }
    }
    if ($symbols.Count -lt 10) {
        throw "Unexpectedly found only $($symbols.Count) exported symbols in $($dllFile.Name)"
    }
    $defLines = @("LIBRARY $($dllFile.Name)", "EXPORTS") + ($symbols | ForEach-Object { "    $_" })
    [System.IO.File]::WriteAllLines($defPath, $defLines)
    Write-Host "Extracted $($symbols.Count) exported symbols into mpv.def"
}

$outLib = Join-Path $libDir "mpv.lib"
Write-Host "Generating $outLib (/machine:$libMachine) using $libExe..."
& $libExe "/def:$defPath" "/name:$($dllFile.Name)" "/out:$outLib" "/machine:$libMachine"
if ($LASTEXITCODE -ne 0 -or -not (Test-Path $outLib)) {
    throw "lib.exe failed to generate mpv.lib (exit $LASTEXITCODE)"
}

"MPV_LIB_DIR=$libDir" | Out-File -FilePath $env:GITHUB_ENV -Encoding utf8 -Append
"MPV_DLL_NAME=$($dllFile.Name)" | Out-File -FilePath $env:GITHUB_ENV -Encoding utf8 -Append
$libDir | Out-File -FilePath $env:GITHUB_PATH -Encoding utf8 -Append
Write-Host "Configured MPV_LIB_DIR=$libDir (arch=$assetArch, DLL=$($dllFile.Name))"
Get-ChildItem $libDir
