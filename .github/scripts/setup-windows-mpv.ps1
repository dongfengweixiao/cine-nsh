# Downloads prebuilt libmpv x86_64 Windows SDK (shinchiro/mpv-winbuild-cmake),
# generates an MSVC import library (mpv.lib) from mpv.def, and exports
# MPV_LIB_DIR + PATH for GitHub Actions steps.
Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

$workDir = Join-Path $env:RUNNER_TEMP "mpv-win-sdk"
New-Item -ItemType Directory -Force -Path $workDir | Out-Null

$headers = @{
    "User-Agent" = "cine-h-ci"
    "Accept"     = "application/vnd.github+json"
}
if ($env:GH_TOKEN) {
    $headers["Authorization"] = "Bearer $env:GH_TOKEN"
}

Write-Host "Querying latest shinchiro/mpv-winbuild-cmake release..."
$release = Invoke-RestMethod -Uri "https://api.github.com/repos/shinchiro/mpv-winbuild-cmake/releases/latest" -Headers $headers
$asset = $release.assets | Where-Object { $_.name -match '^mpv-dev-x86_64-[0-9].*\.7z$' -and $_.name -notmatch 'v3' } | Select-Object -First 1
if (-not $asset) {
    $asset = $release.assets | Where-Object { $_.name -match '^mpv-dev-x86_64-.*\.7z$' } | Select-Object -First 1
}
if (-not $asset) {
    throw "Could not find mpv-dev-x86_64 *.7z asset in shinchiro/mpv-winbuild-cmake latest release."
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
$defFile = Get-ChildItem -Path $extractDir -Recurse -Filter "mpv.def" | Select-Object -First 1
if (-not $dllFile -or -not $defFile) {
    throw "Expected libmpv-2.dll and mpv.def inside $($asset.name)"
}

$libDir = Join-Path $workDir "lib"
New-Item -ItemType Directory -Force -Path $libDir | Out-Null
Copy-Item -Path $dllFile.FullName -Destination (Join-Path $libDir "libmpv-2.dll") -Force
Copy-Item -Path $defFile.FullName -Destination (Join-Path $libDir "mpv.def") -Force

# Locate MSVC lib.exe via vswhere so import library generation works across VS versions.
$vswhere = Join-Path ${env:ProgramFiles(x86)} "Microsoft Visual Studio\Installer\vswhere.exe"
$libExe = $null
if (Test-Path $vswhere) {
    $vsPath = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
    if ($vsPath) {
        $libExe = Get-ChildItem -Path (Join-Path $vsPath "VC\Tools\MSVC") -Recurse -Filter "lib.exe" |
            Where-Object { $_.FullName -match 'Hostx64\\x64\\lib\.exe$' } |
            Select-Object -First 1 -ExpandProperty FullName
    }
}
if (-not $libExe) {
    $cmd = Get-Command lib.exe -ErrorAction SilentlyContinue
    if ($cmd) { $libExe = $cmd.Source }
}
if (-not $libExe) {
    throw "Could not locate MSVC lib.exe to generate mpv.lib"
}

$outLib = Join-Path $libDir "mpv.lib"
Write-Host "Generating $outLib using $libExe..."
& $libExe "/def:$(Join-Path $libDir 'mpv.def')" "/out:$outLib" "/machine:x64"
if ($LASTEXITCODE -ne 0 -or -not (Test-Path $outLib)) {
    throw "lib.exe failed to generate mpv.lib (exit $LASTEXITCODE)"
}

"MPV_LIB_DIR=$libDir" | Out-File -FilePath $env:GITHUB_ENV -Encoding utf8 -Append
$libDir | Out-File -FilePath $env:GITHUB_PATH -Encoding utf8 -Append
Write-Host "Configured MPV_LIB_DIR=$libDir"
Get-ChildItem $libDir
