$ErrorActionPreference = "Stop"

$Repository = "ram1234598766-dotcom/Astra-Programming-Lang"
$ReleaseApi = "https://api.github.com/repos/$Repository/releases/latest"
$InstallDirectory = Join-Path $HOME ".astra\bin"
$AssetName = "astra-windows-x86_64.zip"

try {
    $Release = Invoke-RestMethod -Uri $ReleaseApi -Headers @{ "Accept" = "application/vnd.github+json" }
} catch {
    throw "No published Astra release is available yet. Installers become usable when a tested release is published. Details: $($_.Exception.Message)"
}

$Tag = [string]$Release.tag_name
if ([string]::IsNullOrWhiteSpace($Tag)) {
    throw "Could not read the latest release tag from GitHub."
}

$BaseUrl = "https://github.com/$Repository/releases/download/$Tag"
$TemporaryDirectory = Join-Path ([System.IO.Path]::GetTempPath()) ("astra-install-" + [guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Path $TemporaryDirectory | Out-Null

try {
    $ArchivePath = Join-Path $TemporaryDirectory $AssetName
    $ChecksumsPath = Join-Path $TemporaryDirectory "SHA256SUMS"

    Invoke-WebRequest -Uri "$BaseUrl/$AssetName" -OutFile $ArchivePath
    Invoke-WebRequest -Uri "$BaseUrl/SHA256SUMS" -OutFile $ChecksumsPath

    $ChecksumLine = Get-Content -LiteralPath $ChecksumsPath |
        Where-Object { $_ -match ('^([A-Fa-f0-9]{64})\s+\*?' + [regex]::Escape($AssetName) + '$') } |
        Select-Object -First 1

    if (-not $ChecksumLine) {
        throw "SHA256SUMS does not contain a valid checksum for $AssetName."
    }

    $ExpectedHash = ([regex]::Match($ChecksumLine, '^([A-Fa-f0-9]{64})')).Groups[1].Value.ToUpperInvariant()
    $ActualHash = (Get-FileHash -LiteralPath $ArchivePath -Algorithm SHA256).Hash.ToUpperInvariant()

    if ($ActualHash -ne $ExpectedHash) {
        throw "Checksum verification failed. The downloaded archive was not installed."
    }

    $ExtractDirectory = Join-Path $TemporaryDirectory "extracted"
    Expand-Archive -LiteralPath $ArchivePath -DestinationPath $ExtractDirectory -Force

    $Binary = Get-ChildItem -LiteralPath $ExtractDirectory -Filter "astra.exe" -File -Recurse |
        Select-Object -First 1
    if (-not $Binary) {
        throw "The verified archive does not contain astra.exe."
    }

    New-Item -ItemType Directory -Path $InstallDirectory -Force | Out-Null
    Copy-Item -LiteralPath $Binary.FullName -Destination (Join-Path $InstallDirectory "astra.exe") -Force

    $UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
    $PathEntries = @()
    if ($UserPath) {
        $PathEntries = $UserPath -split ";" | Where-Object { $_ }
    }

    if (-not ($PathEntries | Where-Object { $_.TrimEnd("\") -ieq $InstallDirectory.TrimEnd("\") })) {
        $NewUserPath = (@($PathEntries) + $InstallDirectory) -join ";"
        [Environment]::SetEnvironmentVariable("Path", $NewUserPath, "User")
    }

    $CurrentPathEntries = $env:Path -split ";"
    if (-not ($CurrentPathEntries | Where-Object { $_.TrimEnd("\") -ieq $InstallDirectory.TrimEnd("\") })) {
        $env:Path = "$InstallDirectory;$env:Path"
    }

    Write-Host "Astra $Tag installed to $InstallDirectory"
    Write-Host "Open a new PowerShell window, then run: astra --version"
}
finally {
    Remove-Item -LiteralPath $TemporaryDirectory -Recurse -Force -ErrorAction SilentlyContinue
}
