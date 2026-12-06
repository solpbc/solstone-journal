# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (c) 2026 sol pbc
# Prebuild multi-package feature-unified test targets for scripts\win-ci.cmd so
# shared workspace crates compile once per exact feature set instead of once per
# single-package cargo test call, then run the prebuilt test binaries directly
# with the exact same working directory, Cargo metadata env, and filters.
[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [ValidateSet('build', 'run')]
    [string]$Mode,

    [Parameter(Mandatory = $true)]
    [string]$IndexPath,

    [string]$CmdPath,
    [string]$Package,
    [ValidateSet('', 'lib', 'bin', 'test')]
    [string]$Kind = '',
    [string]$Target = '',
    [string]$Features = '',
    [string]$ExactTest = '',
    [switch]$Ignored,
    [string]$SuiteArgs = '',
    [string]$LogPath = ''
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

function Normalize-FeatureKey {
    param([string]$Raw)
    if ([string]::IsNullOrWhiteSpace($Raw)) { return '' }
    $parts = @($Raw.Split(',') | ForEach-Object { $_.Trim() } | Where-Object { $_.Length -gt 0 } | Sort-Object -Unique)
    return ($parts -join ',')
}

function Parse-CmdTokens {
    param([string]$Text)
    $tokens = [Collections.Generic.List[string]]::new()
    foreach ($m in [regex]::Matches($Text, '"([^"]*)"|(\S+)')) {
        if ($m.Groups[1].Success) {
            $tokens.Add($m.Groups[1].Value)
        } else {
            $tokens.Add($m.Groups[2].Value)
        }
    }
    return ,$tokens.ToArray()
}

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
    if ($null -eq $ArgList -or $ArgList.Count -eq 0) { return '' }
    return (@($ArgList | ForEach-Object { Quote-WinArg $_ }) -join ' ')
}

function Parse-WinCiTargets {
    param([string]$Path)
    $rows = [Collections.Generic.List[object]]::new()
    foreach ($line in [IO.File]::ReadAllLines($Path, [Text.Encoding]::UTF8)) {
        $s = $line.Trim()
        if ($s -match '^:ordinary_owner_failed\b') { break }
        if ($s -match '^call\s+:run_exact_library\s+(.+?)(?:\s*\|\|.*)?$') {
            $tok = Parse-CmdTokens $Matches[1]
            $feat = if ($tok.Count -ge 3) { Normalize-FeatureKey $tok[2] } else { '' }
            $rows.Add([pscustomobject]@{ features = $feat; pkg = $tok[0]; kind = 'lib'; target = '' })
        } elseif ($s -match '^call\s+:run_exact_integration\s+(.+?)(?:\s*\|\|.*)?$') {
            $tok = Parse-CmdTokens $Matches[1]
            $feat = if ($tok.Count -ge 4) { Normalize-FeatureKey $tok[3] } else { '' }
            $rows.Add([pscustomobject]@{ features = $feat; pkg = $tok[0]; kind = 'test'; target = $tok[1] })
        } elseif ($s -match '^call\s+:run_exact_binary\s+(.+?)(?:\s*\|\|.*)?$') {
            $tok = Parse-CmdTokens $Matches[1]
            $feat = if ($tok.Count -ge 4) { Normalize-FeatureKey $tok[3] } else { '' }
            $rows.Add([pscustomobject]@{ features = $feat; pkg = $tok[0]; kind = 'bin'; target = $tok[1] })
        } elseif ($s -match '^call\s+:require_journal_test\s+(.+?)(?:\s*\|\|.*)?$') {
            $rows.Add([pscustomobject]@{ features = ''; pkg = 'solstone-core-journal'; kind = 'lib'; target = '' })
        } elseif ($s -match '^call\s+:run_suite\s+(.+?)(?:\s*\|\|.*)?$') {
            $tok = Parse-CmdTokens $Matches[1]
            $feat = if ($tok.Count -ge 4) { Normalize-FeatureKey $tok[3] } else { '' }
            $rows.Add([pscustomobject]@{ features = $feat; pkg = $tok[0]; kind = $tok[1]; target = $tok[2] })
        }
    }
    return ,$rows.ToArray()
}

function Invoke-RustupLine {
    param(
        [Parameter(Mandatory = $true)][string]$RustupExe,
        [Parameter(Mandatory = $true)][string[]]$ArgList,
        [Parameter(Mandatory = $true)][string]$WorkingDir,
        [int]$TimeoutMs = 30000
    )
    $psi = [Diagnostics.ProcessStartInfo]::new()
    $psi.FileName = $RustupExe
    $psi.Arguments = Join-WinArgs $ArgList
    $psi.WorkingDirectory = $WorkingDir
    $psi.UseShellExecute = $false
    $psi.RedirectStandardOutput = $true
    $psi.RedirectStandardError = $false
    $psi.StandardOutputEncoding = [Text.Encoding]::UTF8
    $proc = [Diagnostics.Process]::Start($psi)
    try {
        $outTask = $proc.StandardOutput.ReadToEndAsync()
        if (-not $proc.WaitForExit($TimeoutMs)) {
            try { $proc.Kill() } catch { }
            throw ('rustup ' + ($ArgList -join ' ') + ' timed out after ' + $TimeoutMs + ' ms')
        }
        $proc.WaitForExit()
        $text = $outTask.GetAwaiter().GetResult().Trim()
        $rc = $proc.ExitCode
    } finally {
        $proc.Dispose()
    }
    if ($rc -ne 0) {
        throw ('rustup ' + ($ArgList -join ' ') + ' failed with exit ' + $rc)
    }
    if ([string]::IsNullOrWhiteSpace($text) -or $text -match '[\r\n]') {
        throw ('rustup ' + ($ArgList -join ' ') + ' returned empty or multiline stdout')
    }
    return $text
}

function Resolve-ActiveRustToolchain {
    param([Parameter(Mandatory = $true)][string]$RepoRoot)
    $toolchainFile = Join-Path $RepoRoot 'rust-toolchain.toml'
    $hasPin = Test-Path -LiteralPath $toolchainFile -PathType Leaf
    $rustupCmd = Get-Command rustup -CommandType Application -ErrorAction SilentlyContinue
    if ($null -eq $rustupCmd) {
        if ($hasPin) {
            throw ('rust-toolchain.toml is present at ' + $toolchainFile + ' but rustup was not found on PATH')
        }
        return $null
    }
    $activeLine = Invoke-RustupLine -RustupExe $rustupCmd.Source -ArgList @('show', 'active-toolchain') -WorkingDir $RepoRoot
    $toolchain = ($activeLine -split '\s+', 2)[0]
    if ($toolchain -notmatch '^[A-Za-z0-9._+-]+$') {
        throw ('unexpected active toolchain name from rustup: ' + $activeLine)
    }
    $cargoPath = Invoke-RustupLine -RustupExe $rustupCmd.Source -ArgList @('which', 'cargo') -WorkingDir $RepoRoot
    $pinnedCargoPath = Invoke-RustupLine -RustupExe $rustupCmd.Source -ArgList @('which', '--toolchain', $toolchain, 'cargo') -WorkingDir $RepoRoot
    if (-not [IO.Path]::IsPathRooted($cargoPath) -or
        -not $cargoPath.Equals($pinnedCargoPath, [StringComparison]::OrdinalIgnoreCase) -or
        -not [IO.Path]::GetFileName($cargoPath).Equals('cargo.exe', [StringComparison]::OrdinalIgnoreCase) -or
        -not (Test-Path -LiteralPath $cargoPath -PathType Leaf)) {
        throw ('rustup active cargo path mismatch for toolchain ' + $toolchain + ': ' + $cargoPath)
    }
    $binDir = Split-Path -Parent $cargoPath
    $rustcPath = Join-Path $binDir 'rustc.exe'
    if (-not (Test-Path -LiteralPath $rustcPath -PathType Leaf)) {
        throw ('rustup toolchain bin directory missing rustc.exe: ' + $binDir)
    }
    return [ordered]@{
        toolchain       = $toolchain
        toolchain_cargo = $cargoPath
        toolchain_bin   = $binDir
    }
}

function Get-OptionalDocString {
    param($Document, [string]$Name)
    $prop = $Document.PSObject.Properties[$Name]
    if ($null -eq $prop -or $null -eq $prop.Value) { return '' }
    return ([string]$prop.Value).Trim()
}

function Trim-TrailingDirSeparators {
    param([string]$PathValue)
    $trimmed = $PathValue.Trim()
    if ($trimmed.Length -le 3 -and $trimmed -match '^[A-Za-z]:[\\/]$') {
        return $trimmed
    }
    return $trimmed.TrimEnd('\', '/')
}

$repoRoot = Split-Path -Parent $PSScriptRoot

if ($Mode -ceq 'build') {
    if ([string]::IsNullOrWhiteSpace($CmdPath)) { throw '-CmdPath is required for -Mode build' }
    $cmdFull = if ([IO.Path]::IsPathRooted($CmdPath)) { $CmdPath } else { Join-Path $repoRoot $CmdPath }
    $resolvedToolchain = Resolve-ActiveRustToolchain -RepoRoot $repoRoot
    if ($null -ne $resolvedToolchain) {
        Write-Output ('JOURNAL_WIN_CI_BATCH_TOOLCHAIN toolchain=' + $resolvedToolchain.toolchain + ' cargo=' + $resolvedToolchain.toolchain_cargo)
    }
    $rows = Parse-WinCiTargets -Path $cmdFull

    # Load package metadata once for manifest_path -> (name, version, manifest_dir).
    $metaPsi = [Diagnostics.ProcessStartInfo]::new()
    $metaPsi.FileName = 'cargo'
    $metaPsi.Arguments = 'metadata --manifest-path core\Cargo.toml --locked --offline --no-deps --format-version 1'
    $metaPsi.WorkingDirectory = $repoRoot
    $metaPsi.UseShellExecute = $false
    $metaPsi.RedirectStandardOutput = $true
    $metaPsi.RedirectStandardError = $false
    $metaPsi.StandardOutputEncoding = [Text.Encoding]::UTF8
    $metaProc = [Diagnostics.Process]::Start($metaPsi)
    $metaText = $metaProc.StandardOutput.ReadToEnd()
    $metaProc.WaitForExit()
    if ($metaProc.ExitCode -ne 0) { throw ('cargo metadata failed with exit ' + $metaProc.ExitCode) }
    $metaProc.Dispose()
    $meta = $metaText | ConvertFrom-Json

    $byManifest = @{}
    foreach ($pkg in @($meta.packages)) {
        $mp = [IO.Path]::GetFullPath([string]$pkg.manifest_path).ToLowerInvariant()
        $byManifest[$mp] = [ordered]@{
            pkg_name     = [string]$pkg.name
            pkg_version  = [string]$pkg.version
            manifest_dir = [IO.Path]::GetDirectoryName([IO.Path]::GetFullPath([string]$pkg.manifest_path))
        }
    }

    # Group requested targets by exact normalized feature set.
    $groups = @{}
    foreach ($r in $rows) {
        if (-not $groups.ContainsKey($r.features)) {
            $groups[$r.features] = [Collections.Generic.List[object]]::new()
        }
        $groups[$r.features].Add($r)
    }

    $prebuiltBuckets = [Collections.Generic.List[string]]::new()
    $entries = [ordered]@{}

    foreach ($featKey in @($groups.Keys | Sort-Object)) {
        # Leave test-fixture-pin isolated (early payload sanity runs before prebuild).
        if ($featKey -ceq 'test-fixture-pin') { continue }
        $bucketRows = @($groups[$featKey])
        $pkgs = @($bucketRows | ForEach-Object { $_.pkg } | Sort-Object -Unique)
        if ($pkgs.Count -lt 2) { continue }

        $needLib = (@($bucketRows | Where-Object { $_.kind -ceq 'lib' })).Count -gt 0
        $bins = @($bucketRows | Where-Object { $_.kind -ceq 'bin' } | ForEach-Object { $_.target } | Sort-Object -Unique)
        $tests = @($bucketRows | Where-Object { $_.kind -ceq 'test' } | ForEach-Object { $_.target } | Sort-Object -Unique)

        $cargoArgs = [Collections.Generic.List[string]]::new()
        foreach ($a in @('test', '--manifest-path', 'core\Cargo.toml', '--locked', '--no-run', '--message-format=json-render-diagnostics')) {
            $cargoArgs.Add($a)
        }
        foreach ($p in $pkgs) {
            $cargoArgs.Add('-p')
            $cargoArgs.Add($p)
        }
        if ($featKey.Length -gt 0) {
            $feats = @($featKey.Split(','))
            foreach ($p in $pkgs) {
                foreach ($f in $feats) {
                    $cargoArgs.Add('--features')
                    $cargoArgs.Add(($p + '/' + $f))
                }
            }
        }
        if ($needLib) { $cargoArgs.Add('--lib') }
        foreach ($b in $bins) {
            $cargoArgs.Add('--bin')
            $cargoArgs.Add($b)
        }
        foreach ($t in $tests) {
            $cargoArgs.Add('--test')
            $cargoArgs.Add($t)
        }

        $label = if ($featKey.Length -gt 0) { $featKey } else { 'default' }
        Write-Output ('=== win-ci-batch prebuild [' + $label + '] (' + $pkgs.Count + ' packages, lib=' + $needLib + ', bins=' + $bins.Count + ', tests=' + $tests.Count + ') ===')
        $sw = [Diagnostics.Stopwatch]::StartNew()

        $psi = [Diagnostics.ProcessStartInfo]::new()
        $psi.FileName = 'cargo'
        $psi.Arguments = Join-WinArgs $cargoArgs.ToArray()
        $psi.WorkingDirectory = $repoRoot
        $psi.UseShellExecute = $false
        $psi.RedirectStandardOutput = $true
        $psi.RedirectStandardError = $false
        $psi.StandardOutputEncoding = [Text.Encoding]::UTF8
        $proc = [Diagnostics.Process]::Start($psi)
        try {
            while ($null -ne ($jline = $proc.StandardOutput.ReadLine())) {
                if (-not $jline.StartsWith('{')) { continue }
                $obj = $jline | ConvertFrom-Json
                if ($null -eq $obj.PSObject.Properties['reason'] -or $obj.reason -cne 'compiler-artifact') { continue }
                if ($null -eq $obj.PSObject.Properties['executable'] -or [string]::IsNullOrEmpty([string]$obj.executable)) { continue }
                if ($null -eq $obj.PSObject.Properties['profile'] -or $obj.profile.test -ne $true) { continue }
                $mp = [IO.Path]::GetFullPath([string]$obj.manifest_path).ToLowerInvariant()
                if (-not $byManifest.ContainsKey($mp)) { continue }
                $pm = $byManifest[$mp]
                $kinds = @($obj.target.kind | ForEach-Object { [string]$_ })
                $entryKind = $null
                $entryTarget = ''
                if (($kinds -contains 'lib') -or ($kinds -contains 'rlib') -or ($kinds -contains 'proc-macro')) {
                    $entryKind = 'lib'
                } elseif ($kinds -contains 'bin') {
                    $entryKind = 'bin'
                    $entryTarget = [string]$obj.target.name
                } elseif ($kinds -contains 'test') {
                    $entryKind = 'test'
                    $entryTarget = [string]$obj.target.name
                }
                if ($null -eq $entryKind) { continue }
                $k = ($featKey + '|' + $pm.pkg_name + '|' + $entryKind + '|' + $entryTarget)
                $entries[$k] = [ordered]@{
                    exe          = [string]$obj.executable
                    pkg_name     = $pm.pkg_name
                    pkg_version  = $pm.pkg_version
                    manifest_dir = $pm.manifest_dir
                }
            }
            $proc.WaitForExit()
            $rc = $proc.ExitCode
        } finally {
            $proc.Dispose()
        }
        $sw.Stop()
        if ($rc -ne 0) {
            [Console]::Error.WriteLine(('ERROR: win-ci-batch prebuild [' + $label + '] failed with exit ' + $rc))
            exit $rc
        }

        # Fail closed: every requested target in this bucket must have a compiled .exe.
        $uniqueKeys = @($bucketRows | ForEach-Object { $_.features + '|' + $_.pkg + '|' + $_.kind + '|' + $_.target } | Sort-Object -Unique)
        foreach ($uk in $uniqueKeys) {
            if (-not $entries.Contains($uk)) {
                throw ('win-ci-batch prebuild missing compiled test executable for key: ' + $uk)
            }
            if (-not (Test-Path -LiteralPath $entries[$uk].exe)) {
                throw ('win-ci-batch prebuild executable absent on disk: ' + $entries[$uk].exe)
            }
        }
        $prebuiltBuckets.Add($featKey)
        Write-Output ('JOURNAL_WIN_CI_BATCH_PREBUILD bucket=' + $label + ' packages=' + $pkgs.Count + ' targets=' + $uniqueKeys.Count + ' seconds=' + [Math]::Round($sw.Elapsed.TotalSeconds, 1))
    }

    $indexFull = if ([IO.Path]::IsPathRooted($IndexPath)) { $IndexPath } else { Join-Path $repoRoot $IndexPath }
    $parentDir = Split-Path -Parent $indexFull
    if (-not (Test-Path -LiteralPath $parentDir)) { New-Item -ItemType Directory -Path $parentDir -Force | Out-Null }
    $doc = [ordered]@{
        schema  = 1
        buckets = $prebuiltBuckets.ToArray()
        entries = $entries
    }
    if ($null -ne $resolvedToolchain) {
        $doc['toolchain'] = $resolvedToolchain.toolchain
        $doc['toolchain_cargo'] = $resolvedToolchain.toolchain_cargo
        $doc['toolchain_bin'] = $resolvedToolchain.toolchain_bin
    }
    [IO.File]::WriteAllText($indexFull, ($doc | ConvertTo-Json -Depth 6), [Text.UTF8Encoding]::new($false))
    exit 0
}

# -Mode run
$indexFull = if ([IO.Path]::IsPathRooted($IndexPath)) { $IndexPath } else { Join-Path $repoRoot $IndexPath }
if (-not (Test-Path -LiteralPath $indexFull)) { exit 86 }
$doc = [IO.File]::ReadAllText($indexFull, [Text.Encoding]::UTF8) | ConvertFrom-Json
$normFeat = Normalize-FeatureKey $Features
$key = ($normFeat + '|' + $Package + '|' + $Kind + '|' + $Target)
$bucketHit = @($doc.buckets) -ccontains $normFeat
$entryProp = $doc.entries.PSObject.Properties[$key]
if ($null -eq $entryProp) {
    if ($bucketHit) {
        [Console]::Error.WriteLine(('ERROR: win-ci-batch missing prebuilt test binary in prebuilt bucket for ' + $key))
        exit 1
    }
    exit 86
}
$entry = $entryProp.Value
if (-not (Test-Path -LiteralPath $entry.exe)) {
    [Console]::Error.WriteLine(('ERROR: win-ci-batch prebuilt executable missing on disk: ' + $entry.exe))
    exit 1
}

$tmpDir = Join-Path $repoRoot 'core\target\tmp'
if (-not (Test-Path -LiteralPath $tmpDir)) { New-Item -ItemType Directory -Path $tmpDir -Force | Out-Null }

$runArgs = [Collections.Generic.List[string]]::new()
if ($ExactTest.Length -gt 0) {
    $runArgs.Add('--exact')
    $runArgs.Add($ExactTest)
    if ($Ignored) { $runArgs.Add('--ignored') }
    $runArgs.Add('--show-output')
} elseif (-not [string]::IsNullOrWhiteSpace($SuiteArgs)) {
    foreach ($t in (Parse-CmdTokens $SuiteArgs)) {
        $runArgs.Add($t)
    }
}

$psi = [Diagnostics.ProcessStartInfo]::new()
$psi.FileName = [string]$entry.exe
$psi.Arguments = Join-WinArgs $runArgs.ToArray()
$psi.WorkingDirectory = [string]$entry.manifest_dir
$psi.UseShellExecute = $false
$psi.EnvironmentVariables['CARGO_MANIFEST_DIR'] = [string]$entry.manifest_dir
$psi.EnvironmentVariables['CARGO_PKG_NAME'] = [string]$entry.pkg_name
$psi.EnvironmentVariables['CARGO_PKG_VERSION'] = [string]$entry.pkg_version
$psi.EnvironmentVariables['CARGO_TARGET_TMPDIR'] = $tmpDir
$recordedToolchain = Get-OptionalDocString -Document $doc -Name 'toolchain'
$recordedCargo = Get-OptionalDocString -Document $doc -Name 'toolchain_cargo'
$recordedBin = Get-OptionalDocString -Document $doc -Name 'toolchain_bin'
$presentToolchainFields = @($recordedToolchain, $recordedCargo, $recordedBin | Where-Object { $_.Length -gt 0 }).Count
if ($presentToolchainFields -gt 0 -and $presentToolchainFields -lt 3) {
    throw 'win-ci-batch index contains partial toolchain fields; rebuild the batch index'
}
$callerPinnedToolchain = $psi.EnvironmentVariables.ContainsKey('RUSTUP_TOOLCHAIN') -and
    -not [string]::IsNullOrWhiteSpace([string]$psi.EnvironmentVariables['RUSTUP_TOOLCHAIN'])
if ($presentToolchainFields -eq 3 -and -not $callerPinnedToolchain) {
    if (-not (Test-Path -LiteralPath $recordedCargo -PathType Leaf)) {
        throw ('win-ci-batch recorded toolchain cargo missing on disk: ' + $recordedCargo)
    }
    if (-not (Test-Path -LiteralPath (Join-Path $recordedBin 'rustc.exe') -PathType Leaf)) {
        throw ('win-ci-batch recorded toolchain bin missing rustc.exe: ' + $recordedBin)
    }
    $psi.EnvironmentVariables['RUSTUP_TOOLCHAIN'] = $recordedToolchain
    $curPath = if ($psi.EnvironmentVariables.ContainsKey('PATH')) { [string]$psi.EnvironmentVariables['PATH'] } else { '' }
    $firstPath = if ($curPath.Length -gt 0) { Trim-TrailingDirSeparators (($curPath -split ';', 2)[0]) } else { '' }
    $normBin = Trim-TrailingDirSeparators $recordedBin
    if (-not $firstPath.Equals($normBin, [StringComparison]::OrdinalIgnoreCase)) {
        $psi.EnvironmentVariables['PATH'] = if ($curPath.Length -eq 0) { $recordedBin } else { $recordedBin + ';' + $curPath }
    }
    $psi.EnvironmentVariables['CARGO'] = $recordedCargo
} elseif (-not $psi.EnvironmentVariables.ContainsKey('CARGO') -or
    [string]::IsNullOrWhiteSpace([string]$psi.EnvironmentVariables['CARGO'])) {
    $cargoCmd = Get-Command cargo -CommandType Application -ErrorAction SilentlyContinue
    if ($null -ne $cargoCmd) { $psi.EnvironmentVariables['CARGO'] = $cargoCmd.Source }
}

if ($LogPath.Length -gt 0) {
    $logFull = if ([IO.Path]::IsPathRooted($LogPath)) { $LogPath } else { Join-Path $repoRoot $LogPath }
    $psi.RedirectStandardOutput = $true
    $psi.RedirectStandardError = $true
    $psi.StandardOutputEncoding = [Text.Encoding]::UTF8
    $psi.StandardErrorEncoding = [Text.Encoding]::UTF8
    $proc = [Diagnostics.Process]::Start($psi)
    try {
        $outTask = $proc.StandardOutput.ReadToEndAsync()
        $errTask = $proc.StandardError.ReadToEndAsync()
        $proc.WaitForExit()
        $stdout = $outTask.GetAwaiter().GetResult()
        $stderr = $errTask.GetAwaiter().GetResult()
        $rc = $proc.ExitCode
    } finally {
        $proc.Dispose()
    }
    $combined = if ($stderr.Length -gt 0) {
        if ($stderr.EndsWith("`n")) { $stderr + $stdout } else { $stderr + "`r`n" + $stdout }
    } else {
        $stdout
    }
    [IO.File]::WriteAllText($logFull, $combined, [Text.UTF8Encoding]::new($false))
    exit $rc
}

Write-Output ('     Running ' + $Kind + ' ' + $Package + $(if ($Target.Length -gt 0) { ' (' + $Target + ')' } else { '' }) + ' [' + $entry.exe + ']')
$psi.RedirectStandardOutput = $false
$psi.RedirectStandardError = $false
$proc = [Diagnostics.Process]::Start($psi)
try {
    $proc.WaitForExit()
    $rc = $proc.ExitCode
} finally {
    $proc.Dispose()
}
exit $rc
