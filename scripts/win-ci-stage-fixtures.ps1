# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (c) 2026 sol pbc
# Build and stage immutable SHA-256-bound native fixture binaries for Windows
# registry suites (windows_hosted_native_exit) so nested cargo build calls are
# eliminated without sharing feature flags between solstone-core and describe/depict.
[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [string]$RepositoryRoot,

    [Parameter(Mandatory = $true)]
    [string]$StageDir,

    [Parameter(Mandatory = $true)]
    [string]$EnvScriptPath
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

function Quote-WinArg {
    param([string]$Arg)
    if ($Arg.Length -eq 0) { return '""' }
    if ($Arg -notmatch '[\s"]') { return $Arg }
    $sb = [Text.StringBuilder]::new()
    [void]$sb.Append('"')
    $bs = 0
    for ($i = 0; $i -lt $Arg.Length; $i++) {
        $ch = $Arg[$i]
        if ($ch -eq '\') {
            $bs++
        } elseif ($ch -eq '"') {
            [void]$sb.Append('\', $bs * 2 + 1)
            [void]$sb.Append('"')
            $bs = 0
        } else {
            if ($bs -gt 0) {
                [void]$sb.Append('\', $bs)
                $bs = 0
            }
            [void]$sb.Append($ch)
        }
    }
    if ($bs -gt 0) {
        [void]$sb.Append('\', $bs * 2)
    }
    [void]$sb.Append('"')
    return $sb.ToString()
}

function Join-WinArgs {
    param([string[]]$ArgList)
    return (@($ArgList | ForEach-Object { Quote-WinArg $_ }) -join ' ')
}

function Invoke-CargoBuildArtifacts {
    param(
        [Parameter(Mandatory = $true)][string]$WorkingDir,
        [Parameter(Mandatory = $true)][string[]]$CargoArgs,
        [Parameter(Mandatory = $true)][hashtable]$ExpectedFeaturesByBinary
    )
    $psi = [Diagnostics.ProcessStartInfo]::new()
    $psi.FileName = 'cargo'
    $psi.Arguments = Join-WinArgs $CargoArgs
    $psi.WorkingDirectory = $WorkingDir
    $psi.UseShellExecute = $false
    $psi.RedirectStandardOutput = $true
    $psi.RedirectStandardError = $false
    $psi.StandardOutputEncoding = [Text.Encoding]::UTF8

    $artifacts = @{}
    $proc = [Diagnostics.Process]::Start($psi)
    try {
        while ($null -ne ($line = $proc.StandardOutput.ReadLine())) {
            if (-not $line.StartsWith('{')) { continue }
            $obj = $line | ConvertFrom-Json
            if ($null -eq $obj.PSObject.Properties['reason'] -or $obj.reason -cne 'compiler-artifact') { continue }
            if ($null -eq $obj.PSObject.Properties['executable'] -or [string]::IsNullOrEmpty([string]$obj.executable)) { continue }
            if ($null -ne $obj.PSObject.Properties['profile'] -and $null -ne $obj.profile -and $null -ne $obj.profile.PSObject.Properties['test'] -and $obj.profile.test -eq $true) { continue }
            $binName = [string]$obj.target.name
            if (-not $ExpectedFeaturesByBinary.ContainsKey($binName)) { continue }
            $kinds = @($obj.target.kind | ForEach-Object { [string]$_ })
            if (-not ($kinds -contains 'bin')) { continue }
            $rawFeats = if ($null -ne $obj.PSObject.Properties['features'] -and $null -ne $obj.features) { @($obj.features) } else { @() }
            $actualFeats = @($rawFeats | ForEach-Object { [string]$_ } | Sort-Object -Unique)
            $expectedFeats = @($ExpectedFeaturesByBinary[$binName] | Sort-Object -Unique)
            if (($actualFeats -join ',') -cne ($expectedFeats -join ',')) {
                throw ('feature mismatch for fixture binary ' + $binName + ': expected [' + ($expectedFeats -join ',') + '], got [' + ($actualFeats -join ',') + ']')
            }
            $artifacts[$binName] = [string]$obj.executable
        }
        $proc.WaitForExit()
        $rc = $proc.ExitCode
    } finally {
        $proc.Dispose()
    }
    if ($rc -ne 0) {
        throw ('cargo build failed with exit ' + $rc + ' for args: ' + ($CargoArgs -join ' '))
    }
    foreach ($binName in @($ExpectedFeaturesByBinary.Keys | Sort-Object)) {
        if (-not $artifacts.ContainsKey($binName)) {
            throw ('cargo build did not emit executable artifact for ' + $binName)
        }
        if (-not (Test-Path -LiteralPath $artifacts[$binName] -PathType Leaf)) {
            throw ('built executable missing on disk for ' + $binName + ': ' + $artifacts[$binName])
        }
    }
    return $artifacts
}

$repoFull = [IO.Path]::GetFullPath($RepositoryRoot)
$stageFull = if ([IO.Path]::IsPathRooted($StageDir)) { [IO.Path]::GetFullPath($StageDir) } else { [IO.Path]::GetFullPath((Join-Path $repoFull $StageDir)) }
$envFull = if ([IO.Path]::IsPathRooted($EnvScriptPath)) { [IO.Path]::GetFullPath($EnvScriptPath) } else { [IO.Path]::GetFullPath((Join-Path $repoFull $EnvScriptPath)) }

$featuresFile = Join-Path $repoFull 'core\distribution\shipped-core-features.txt'
if (-not (Test-Path -LiteralPath $featuresFile -PathType Leaf)) {
    throw ('shipped core features file missing: ' + $featuresFile)
}
$shippedFeatures = @(
    [IO.File]::ReadAllLines($featuresFile, [Text.Encoding]::UTF8) |
    ForEach-Object { $_.Trim() } |
    Where-Object { $_.Length -gt 0 -and -not $_.StartsWith('#') } |
    Sort-Object -Unique
)
if ($shippedFeatures.Count -eq 0) {
    throw ('shipped core features file yielded zero features: ' + $featuresFile)
}
$shippedFeatureArg = $shippedFeatures -join ','

Write-Output '=== building default-feature fixture binaries (solstone-core-describe, solstone-core-depict) ==='
$defaultArtifacts = Invoke-CargoBuildArtifacts -WorkingDir $repoFull -CargoArgs @(
    'build', '--manifest-path', 'core\Cargo.toml', '--locked',
    '-p', 'solstone-core-describe', '--bin', 'solstone-core-describe',
    '-p', 'solstone-core-depict', '--bin', 'solstone-core-depict',
    '--message-format=json-render-diagnostics'
) -ExpectedFeaturesByBinary @{
    'solstone-core-describe' = @()
    'solstone-core-depict'   = @()
}

Write-Output ('=== building shipped-feature fixture binary (solstone-core features=' + $shippedFeatureArg + ') ===')
$coreArtifacts = Invoke-CargoBuildArtifacts -WorkingDir $repoFull -CargoArgs @(
    'build', '--manifest-path', 'core\Cargo.toml', '--locked',
    '-p', 'solstone-core', '--bin', 'solstone-core',
    '--features', $shippedFeatureArg,
    '--message-format=json-render-diagnostics'
) -ExpectedFeaturesByBinary @{
    'solstone-core' = $shippedFeatures
}

if (Test-Path -LiteralPath $stageFull) {
    Remove-Item -LiteralPath $stageFull -Recurse -Force
}
New-Item -ItemType Directory -Path $stageFull -Force | Out-Null

$fixtures = @(
    @{ pkg = 'solstone-core';          bin = 'solstone-core';          src = $coreArtifacts['solstone-core'];             pathEnv = 'SOLSTONE_WIN_CI_PREBUILT_SOLSTONE_CORE';          shaEnv = 'SOLSTONE_WIN_CI_PREBUILT_SOLSTONE_CORE_SHA256' },
    @{ pkg = 'solstone-core-describe'; bin = 'solstone-core-describe'; src = $defaultArtifacts['solstone-core-describe'];   pathEnv = 'SOLSTONE_WIN_CI_PREBUILT_SOLSTONE_CORE_DESCRIBE'; shaEnv = 'SOLSTONE_WIN_CI_PREBUILT_SOLSTONE_CORE_DESCRIBE_SHA256' },
    @{ pkg = 'solstone-core-depict';   bin = 'solstone-core-depict';   src = $defaultArtifacts['solstone-core-depict'];     pathEnv = 'SOLSTONE_WIN_CI_PREBUILT_SOLSTONE_CORE_DEPICT';   shaEnv = 'SOLSTONE_WIN_CI_PREBUILT_SOLSTONE_CORE_DEPICT_SHA256' }
)

$cmdLines = [Collections.Generic.List[string]]::new()
$cmdLines.Add('set "SOLSTONE_WIN_CI_REQUIRE_PREBUILT=1"')

foreach ($fx in $fixtures) {
    $srcPath = [string]$fx.src
    $dstPath = Join-Path $stageFull ($fx.bin + '.exe')
    if ($dstPath -match '[%"&\r\n]') {
        throw ('staged fixture path contains unsafe cmd.exe character: ' + $dstPath)
    }
    $srcHash = (Get-FileHash -LiteralPath $srcPath -Algorithm SHA256).Hash.ToLowerInvariant()
    [IO.File]::Copy($srcPath, $dstPath, $false)
    $dstHash = (Get-FileHash -LiteralPath $dstPath -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($dstHash -cne $srcHash) {
        throw ('staged fixture digest changed during copy for ' + $fx.bin)
    }
    $cmdLines.Add(('set "' + $fx.pathEnv + '=' + $dstPath + '"'))
    $cmdLines.Add(('set "' + $fx.shaEnv + '=' + $dstHash + '"'))
    Write-Output ('JOURNAL_WIN_CI_STAGE_FIXTURE package=' + $fx.pkg + ' binary=' + $fx.bin + ' path=' + $dstPath + ' sha256=' + $dstHash)
}

$envParent = Split-Path -Parent $envFull
if (-not (Test-Path -LiteralPath $envParent)) {
    New-Item -ItemType Directory -Path $envParent -Force | Out-Null
}
[IO.File]::WriteAllText($envFull, (($cmdLines -join "`r`n") + "`r`n"), [Text.Encoding]::ASCII)
exit 0
