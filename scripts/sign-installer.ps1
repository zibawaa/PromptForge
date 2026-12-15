<#
.SYNOPSIS
  Signs PromptForge Windows binaries and the NSIS setup installer with a trusted
  Authenticode code signing certificate, verifies signatures, and writes SHA256SUMS.txt.

.DESCRIPTION
  Supports signing from either a local PFX certificate file (-PfxPath / -PfxPassword)
  or a trusted certificate thumbprint in the Windows Certificate Store (-Thumbprint).
  Uses SHA-256 file digests and RFC 3161 timestamping (http://timestamp.digicert.com).
#>
param(
  [string]$Thumbprint = $env:WINDOWS_SIGN_THUMBPRINT,
  [string]$PfxPath = $env:WINDOWS_CERT_PFX_PATH,
  [string]$PfxPassword = $env:WINDOWS_CERT_PFX_PASSWORD,
  [string]$TimestampUrl = "http://timestamp.digicert.com"
)

$ErrorActionPreference = "Stop"

$repoRoot = Split-Path -Parent $PSScriptRoot
$appExe = Join-Path $repoRoot "src-tauri\target\release\prompt-forge.exe"
$nsisDir = Join-Path $repoRoot "src-tauri\target\release\bundle\nsis"
$setupExe = Get-ChildItem -Path $nsisDir -Filter "*-setup.exe" -ErrorAction SilentlyContinue | Select-Object -First 1

if (-not $setupExe) {
  throw "No setup.exe found in $nsisDir. Run 'pnpm tauri build --bundles nsis' first."
}

$signtool = Get-ChildItem "C:\Program Files (x86)\Windows Kits\10\bin" -Recurse -Filter "signtool.exe" -ErrorAction SilentlyContinue |
  Where-Object { $_.FullName -like "*\x64\signtool.exe" } |
  Sort-Object FullName |
  Select-Object -Last 1

if (-not $signtool) {
  throw "Windows SDK x64 signtool.exe not found under Program Files (x86)\Windows Kits\10\bin."
}

$targets = @()
if (Test-Path $appExe) { $targets += $appExe }
$targets += $setupExe.FullName

$hasCreds = (-not [string]::IsNullOrWhiteSpace($PfxPath) -and (Test-Path $PfxPath)) -or (-not [string]::IsNullOrWhiteSpace($Thumbprint))

if (-not $hasCreds) {
  Write-Warning "No trusted code-signing certificate provided (-Thumbprint or -PfxPath). Skipping Authenticode signature and generating SHA256SUMS.txt only."
} else {
  foreach ($file in $targets) {
    Write-Host "Signing $file ..."
    if (-not [string]::IsNullOrWhiteSpace($PfxPath) -and (Test-Path $PfxPath)) {
      if ([string]::IsNullOrWhiteSpace($PfxPassword)) {
        & $signtool.FullName sign /fd SHA256 /tr $TimestampUrl /td SHA256 /f $PfxPath $file
      } else {
        & $signtool.FullName sign /fd SHA256 /tr $TimestampUrl /td SHA256 /f $PfxPath /p $PfxPassword $file
      }
    } else {
      & $signtool.FullName sign /fd SHA256 /tr $TimestampUrl /td SHA256 /sha1 $Thumbprint $file
    }
    if ($LASTEXITCODE -ne 0) {
      throw "signtool sign failed for $file"
    }

    Write-Host "Verifying Authenticode signature for $file ..."
    & $signtool.FullName verify /pa /v $file
    if ($LASTEXITCODE -ne 0) {
      throw "signtool verify failed for $file"
    }
  }
}

$sha = (Get-FileHash -Path $setupExe.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
$sumsPath = Join-Path $nsisDir "SHA256SUMS.txt"
"$sha  $($setupExe.Name)" | Out-File -FilePath $sumsPath -Encoding ascii -NoNewline
Write-Host "Wrote checksums to $sumsPath"
Write-Host "$sha  $($setupExe.Name)"
