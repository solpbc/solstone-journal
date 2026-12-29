# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (c) 2026 sol pbc
#
# Executes a targeted Windows landing plan produced by
# `solstone-ci windows-landing-plan`. Runs Windows clippy (default + classified
# features), prebuilds required fixture binaries, runs unit + Windows
# integration tests for the selected crates, and enforces non-zero executed
# test counts. A clippy or fixture build failure stops the run. A red test run
# does not: the rest still run, and the end names every red package.
# PowerShell 5.1 and ASCII compatible.

param(
    [Parameter(Mandatory = $true)][string]$PlanPath,
    [Parameter(Mandatory = $true)][string]$ResultPath,
    [string]$TestFilter = ''
)

$ErrorActionPreference = 'Stop'

if (-not (Test-Path -LiteralPath $PlanPath -PathType Leaf)) {
    Write-Output "ERROR: landing plan file is absent: $PlanPath"
    exit 1
}

$plan = Get-Content -Raw -LiteralPath $PlanPath | ConvertFrom-Json
if ($plan.schema -ne 'solstone.journal.win-landing-plan.v1') {
    Write-Output "ERROR: unexpected landing plan schema: $($plan.schema)"
    exit 1
}
$packages = @($plan.packages)
if ($packages.Count -eq 0) {
    Write-Output 'ERROR: landing plan contains no packages'
    exit 1
}

$logRoot = Join-Path (Split-Path -Parent $ResultPath) 'win-ci-landing-logs'
New-Item -ItemType Directory -Force -Path $logRoot | Out-Null

function Invoke-CargoChecked([string]$Label, [string[]]$CargoArgs) {
    Write-Output "=== $Label ==="
    $prevPref = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    try {
        & cargo @CargoArgs
        $code = $LASTEXITCODE
    } finally {
        $ErrorActionPreference = $prevPref
    }
    if ($code -ne 0) {
        Write-Output "ERROR: $Label failed (exit $code)"
        exit $code
    }
}

# 1. Windows clippy (default features, all targets of selected packages)
$clippyBase = @('clippy', '--manifest-path', 'core\Cargo.toml', '--locked', '--offline')
foreach ($pkg in $packages) {
    $clippyBase += @('-p', [string]$pkg)
}
$clippyBase += @('--all-targets')
Invoke-CargoChecked 'cargo clippy (Windows landing, default features)' ($clippyBase + @('--', '-D', 'warnings'))

# 2. Windows clippy (classified package-qualified features, if any)
$clippyFeatures = @($plan.clippy_features)
if ($clippyFeatures.Count -gt 0) {
    $featureSpec = $clippyFeatures -join ' '
    Invoke-CargoChecked 'cargo clippy (Windows landing, classified features)' ($clippyBase + @('--features', $featureSpec, '--', '-D', 'warnings'))
}

# 3. Prebuild fixture binaries required by selected crates (e.g. solstone-system-test-child)
foreach ($bin in @($plan.prebuild_bins)) {
    $buildArgs = @('build', '--manifest-path', 'core\Cargo.toml', '--locked', '--offline', '-p', [string]$bin.package, '--bin', [string]$bin.bin)
    $binFeatures = @($bin.features)
    if ($binFeatures.Count -gt 0) {
        $buildArgs += @('--features', ($binFeatures -join ','))
    }
    Invoke-CargoChecked "cargo build prebuild fixture $($bin.package)::$($bin.bin)" $buildArgs
}

# 4. Run each planned test invocation, capturing stdout separately from stderr so
#    libtest summary lines are parsed cleanly without PS 5.1 NativeCommandError.
$totalPassed = 0
$passedByPackage = @{}
foreach ($pkg in $packages) {
    $passedByPackage[[string]$pkg] = 0
}
$redPackages = @()
$redReasons = @()

$runIndex = 0
foreach ($run in @($plan.test_runs)) {
    $runIndex++
    $label = [string]$run.label
    $pkg = [string]$run.package
    $targetFlags = @($run.target_flags)
    $features = @($run.features)
    $threads = [int]$run.test_threads
    if ($threads -lt 1) { $threads = 1 }

    $testArgs = @('test', '--manifest-path', 'core\Cargo.toml', '--locked', '--offline', '-p', $pkg)
    foreach ($flag in $targetFlags) {
        $testArgs += [string]$flag
    }
    if ($features.Count -gt 0) {
        $testArgs += @('--features', ($features -join ','))
    }
    # A library failure must not hide the same package's program tests.
    $testArgs += '--no-fail-fast'
    $testArgs += '--'
    if ($TestFilter) {
        $testArgs += $TestFilter
    }
    $testArgs += "--test-threads=$threads"

    $outFile = Join-Path $logRoot ("run-$runIndex.stdout.txt")
    $errFile = Join-Path $logRoot ("run-$runIndex.stderr.txt")
    Remove-Item -LiteralPath $outFile, $errFile -Force -ErrorAction SilentlyContinue

    Write-Output "=== cargo test (Windows landing: $label) ==="
    $prevPref = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    try {
        & cargo @testArgs 1>"$outFile" 2>"$errFile"
        $code = $LASTEXITCODE
    } finally {
        $ErrorActionPreference = $prevPref
    }

    if (Test-Path -LiteralPath $errFile -PathType Leaf) {
        $errLines = Get-Content -LiteralPath $errFile -ErrorAction SilentlyContinue
        foreach ($line in $errLines) { Write-Output $line }
    }
    $outLines = @()
    if (Test-Path -LiteralPath $outFile -PathType Leaf) {
        $outLines = @(Get-Content -LiteralPath $outFile -ErrorAction SilentlyContinue)
        foreach ($line in $outLines) { Write-Output $line }
    }

    $runPassed = 0
    $summaryCount = 0
    $failedSummary = ''
    foreach ($line in $outLines) {
        $trimmed = ([string]$line).TrimEnd("`r")
        if ($trimmed -match '^test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured; (\d+) filtered out;') {
            $summaryCount++
            $runPassed += [int]$Matches[2]
            if (($Matches[1] -ne 'ok' -or [int]$Matches[3] -ne 0) -and -not $failedSummary) {
                $failedSummary = $trimmed
            }
        }
    }
    $isIntegrationSuite = ($targetFlags.Count -ge 1 -and $targetFlags[0] -eq '--test')
    $reason = ''
    if ($code -ne 0) {
        $reason = "Windows landing test $label failed (exit $code)"
    } elseif ($failedSummary) {
        $reason = "Windows landing test $label reported failure summary: $failedSummary"
    } elseif ($summaryCount -eq 0) {
        $reason = "Windows landing test $label produced no libtest summary lines"
    } elseif (-not $TestFilter -and $isIntegrationSuite -and $runPassed -le 0) {
        $reason = "Windows landing integration suite $label executed 0 tests"
    }
    if ($reason) {
        Write-Output "ERROR: $reason"
        $redPackages += $pkg
        $redReasons += $reason
    }

    $totalPassed += $runPassed
    $passedByPackage[$pkg] = [int]$passedByPackage[$pkg] + $runPassed
}

if (-not $TestFilter) {
    foreach ($pkg in $packages) {
        $count = [int]$passedByPackage[[string]$pkg]
        if ($count -le 0 -and $redPackages -notcontains [string]$pkg) {
            $redPackages += [string]$pkg
            $redReasons += "package $pkg executed 0 Windows tests (clippy passed, but no unit or Windows integration tests ran; include a dependent crate with tests or run the full gate)"
        }
    }
}

if ($redReasons.Count -gt 0) {
    Write-Output "=== Windows landing: $($redReasons.Count) failed, $runIndex test runs finished ==="
    foreach ($reason in $redReasons) {
        Write-Output "ERROR: $reason"
    }
    Write-Output "ERROR: Windows landing red packages: $(@($redPackages | Select-Object -Unique) -join ',')"
    exit 1
}

if ($totalPassed -le 0) {
    if ($TestFilter) {
        Write-Output "ERROR: --test-filter '$TestFilter' matched 0 tests across [$($packages -join ',')]"
    } else {
        Write-Output "ERROR: Windows landing executed 0 tests across [$($packages -join ',')]"
    }
    exit 1
}

[pscustomobject]@{
    packages = ($packages -join ',')
    tests_passed = $totalPassed
    test_filter = $TestFilter
} | ConvertTo-Json -Compress | Set-Content -LiteralPath $ResultPath -Encoding ascii

exit 0
