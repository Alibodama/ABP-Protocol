[CmdletBinding()]
param(
    [string]$Version = "latest",
    [string]$InstallDir = (Join-Path $env:LOCALAPPDATA "Programs\ABP\bin")
)

$ErrorActionPreference = "Stop"
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

$repository = "Alibodama/ABP-Protocol"
$asset = "abp-windows-x86_64.tar.gz"
$checksumAsset = "$asset.sha256"

if ($Version -eq "latest") {
    $releaseBase = "https://github.com/$repository/releases/latest/download"
} elseif ($Version -match '^v[0-9][A-Za-z0-9.+-]*$') {
    $releaseBase = "https://github.com/$repository/releases/download/$Version"
} else {
    throw "Version must be 'latest' or a release tag such as 'v0.1.0-alpha.3'."
}

$tempDir = Join-Path $env:TEMP ("abp-install-" + [Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Path $tempDir | Out-Null

try {
    $archivePath = Join-Path $tempDir $asset
    $checksumPath = Join-Path $tempDir $checksumAsset
    Invoke-WebRequest -Uri "$releaseBase/$asset" -OutFile $archivePath
    Invoke-WebRequest -Uri "$releaseBase/$checksumAsset" -OutFile $checksumPath

    $expected = ((Get-Content -Raw $checksumPath).Trim() -split '\s+')[0].ToLowerInvariant()
    if ($expected -notmatch '^[0-9a-f]{64}$') {
        throw "The release SHA-256 sidecar is malformed."
    }

    $actual = (Get-FileHash -Path $archivePath -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($actual -ne $expected) {
        throw "SHA-256 verification failed. Nothing was installed."
    }

    $extractDir = Join-Path $tempDir "extracted"
    New-Item -ItemType Directory -Path $extractDir | Out-Null
    & tar.exe -xzf $archivePath -C $extractDir
    if ($LASTEXITCODE -ne 0) {
        throw "Unable to extract the ABP release archive."
    }

    $binaries = @(
        "abp-server.exe",
        "abp-client.exe",
        "abp-forward.exe",
        "abp-socks.exe",
        "abp-manager.exe"
    )
    foreach ($binary in $binaries) {
        $source = Join-Path $extractDir $binary
        if (-not (Test-Path $source -PathType Leaf)) {
            throw "The release archive is missing $binary."
        }
    }

    New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
    foreach ($binary in $binaries) {
        Copy-Item -Path (Join-Path $extractDir $binary) -Destination (Join-Path $InstallDir $binary) -Force
    }

    $userPath = [Environment]::GetEnvironmentVariable("Path", "User")
    $entries = @()
    if ($userPath) {
        $entries = $userPath -split ';' | Where-Object { $_ }
    }
    $alreadyPresent = $entries | Where-Object {
        $_.TrimEnd('\') -ieq $InstallDir.TrimEnd('\')
    }
    if (-not $alreadyPresent) {
        [Environment]::SetEnvironmentVariable("Path", ((@($entries) + $InstallDir) -join ';'), "User")
        Write-Host "Added $InstallDir to your user PATH. Restart PowerShell to use it."
    }

    Write-Host "ABP binaries installed in $InstallDir"
    foreach ($binary in $binaries) {
        & (Join-Path $InstallDir $binary) --version
        if ($LASTEXITCODE -ne 0) {
            throw "Installed binary failed its version check: $binary"
        }
    }
}
finally {
    Remove-Item -Path $tempDir -Recurse -Force -ErrorAction SilentlyContinue
}
