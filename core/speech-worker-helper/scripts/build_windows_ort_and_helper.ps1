# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (c) 2026 sol pbc
#
# Network-denied controlled offline Windows x64 and ARM64 build for
# solstone-speech-worker (speech-worker-v1 through v4). Rebuild a published
# version from the commit named in its own SOURCE-DIRECTIONS.md: the helper here
# needs ort-session-options.patch, which only v4 applies.
#   1. CPU-only reduced-ops ONNX Runtime 1.25.0 (37-op Indic config for v1 or
#      unified speech config for v2 to v4, telemetry OFF, contrib/ML ops OFF,
#      ARM64 FP16 activation patch + Arm KleidiAI v1.20.0).
#   2. Static sherpa-onnx (pinned local archives seeded in build root
#      under outbound firewall deny rules; v1/v2 kaldi-hmm-gmm /MT->/MD patch
#      verified preimage/postimage).
#   3. solstone-speech-worker.exe + speech_eval_driver.exe (x64 & ARM64,
#      Cargo --locked --offline).
#   4. PE machine, dumpbin /dependents, string, CMakeCache, and pre-signing
#      SHA-256 receipt checks.

[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)][string]$RepositoryRoot,
    [Parameter(Mandatory = $true)][string]$InputsRoot,
    [Parameter(Mandatory = $true)][string]$WorkRoot,
    [Parameter(Mandatory = $true)][string]$OutputRoot,
    [Parameter(Mandatory = $true)][string]$ReportRoot,
    [Parameter(Mandatory = $false)][string]$ExpectedProductCommit = '',
    [Parameter(Mandatory = $false)][string]$BuilderHost = $env:COMPUTERNAME,
    [Parameter(Mandatory = $false)][ValidateSet('v1', 'v2', 'v3', 'v4')][string]$ComponentVersion = 'v1'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$utf8 = [Text.UTF8Encoding]::new($false)

$FirewallRules = [System.Collections.Generic.List[string]]::new()
$Programs = [System.Collections.Generic.Dictionary[string, string]]::new([StringComparer]::Ordinal)

function Full-Path([string]$Value) {
    if ($Value -notmatch '^[A-Za-z]:[\\/]' -or $Value -match '["%!?&|<>^\r\n]' -or $Value -match '(^|[\\/])\.\.([\\/]|$)') {
        throw "Ordinary absolute path required: $Value"
    }
    return [IO.Path]::GetFullPath($Value).TrimEnd('\', '/')
}

function Require-File([string]$Path, [string]$Label) {
    if (-not [IO.File]::Exists($Path)) { throw "$Label missing: $Path" }
}

function New-FreshRoot([string]$Directory, [string]$Label) {
    if (Test-Path -LiteralPath $Directory) {
        throw "$Label already exists and will not be reused: $Directory"
    }
    New-Item -ItemType Directory -Path $Directory -Force | Out-Null
}

function Sha([string]$File) {
    return (Get-FileHash -LiteralPath $File -Algorithm SHA256).Hash.ToLowerInvariant()
}

function Assert-Sha([string]$File, [string]$Expected, [string]$Label) {
    Require-File $File $Label
    $got = Sha $File
    if ($got -ne $Expected.ToLowerInvariant()) {
        throw "$Label SHA-256 mismatch for $File`: expected $Expected, got $got"
    }
}

function Pe-Machine([string]$File) {
    $bytes = [IO.File]::ReadAllBytes($File)
    if ($bytes.Length -lt 64 -or $bytes[0] -ne 0x4d -or $bytes[1] -ne 0x5a) { throw "Not a PE binary: $File" }
    $off = [BitConverter]::ToInt32($bytes, 0x3c)
    if ($off -lt 0 -or $off + 6 -gt $bytes.Length) { throw "Truncated PE header: $File" }
    return ('0x{0:x4}' -f [BitConverter]::ToUInt16($bytes, $off + 4))
}

function Run-Checked([string]$Label, [string]$Program, [string[]]$Arguments) {
    Write-Host "=== $Label ==="
    Require-File $Program $Label
    $saved = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    $global:LASTEXITCODE = $null
    try {
        & $Program @Arguments
        $code = $global:LASTEXITCODE
    } finally {
        $ErrorActionPreference = $saved
    }
    if ($null -eq $code -or $code -ne 0) {
        throw "$Label failed with exit code $code"
    }
}

function Add-Tool([string]$Label, [string]$Path) {
    $Path = Full-Path $Path
    if (-not [IO.File]::Exists($Path)) { throw "Build tool missing for firewall census ($Label): $Path" }
    if (-not $Programs.ContainsKey($Label)) {
        $Programs.Add($Label, $Path)
    }
}

function Assert-CMakeCache([string]$CachePath, [string[]]$RequiredEntries, [string]$ArchLabel) {
    Require-File $CachePath "ORT $ArchLabel CMakeCache.txt"
    $text = [IO.File]::ReadAllText($CachePath)
    foreach ($entry in $RequiredEntries) {
        $parts = $entry.Split('=', 2)
        $k = [regex]::Escape($parts[0])
        $v = [regex]::Escape($parts[1])
        if ($text -notmatch "(?m)^$k(?::[A-Z_]+)?=$v\r?$") {
            throw "ORT $ArchLabel CMakeCache.txt failed invariant: missing $entry"
        }
    }
}

function Clear-Denies {
    foreach ($n in $FirewallRules) {
        Remove-NetFirewallRule -DisplayName $n -ErrorAction SilentlyContinue
    }
    $FirewallRules.Clear()
}

function Import-VcEnv([string]$Vcvars, [string]$Cmd, [string]$Arch, [string]$Label) {
    $batch = Join-Path $WorkRoot ("vcenv-$Arch.cmd")
    [IO.File]::WriteAllText($batch, "@echo off`r`ncall `"$Vcvars`" $Arch >nul`r`nif errorlevel 1 exit /b %errorlevel%`r`nset`r`n", [Text.Encoding]::ASCII)
    $rawPath = Join-Path $WorkRoot ("vcenv-$Arch.txt")
    $saved = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    $global:LASTEXITCODE = $null
    try {
        & $Cmd /d /s /c ('"' + $batch + '"') > $rawPath
        $code = $global:LASTEXITCODE
    } finally {
        $ErrorActionPreference = $saved
    }
    if ($null -eq $code -or $code -ne 0) { throw "$Label failed with exit code $code" }
    $wanted = @('PATH','INCLUDE','LIB','LIBPATH','VCToolsInstallDir','VCINSTALLDIR','VSINSTALLDIR','WindowsSdkDir','WindowsSDKVersion','WindowsSDKLibVersion','UniversalCRTSdkDir','UCRTVersion','VSCMD_ARG_HOST_ARCH','VSCMD_ARG_TGT_ARCH','VCToolsVersion')
    foreach ($line in [IO.File]::ReadAllLines($rawPath)) {
        $at = $line.IndexOf('=')
        if ($at -gt 0) {
            $key = $line.Substring(0, $at)
            if ($wanted -contains $key) { [Environment]::SetEnvironmentVariable($key, $line.Substring($at + 1), 'Process') }
        }
    }
}

function Save-ProcessEnv {
    $snap = @{}
    foreach ($entry in [Environment]::GetEnvironmentVariables('Process').GetEnumerator()) {
        $snap[[string]$entry.Key] = [string]$entry.Value
    }
    return $snap
}

function Restore-ProcessEnv([hashtable]$Snap) {
    $currentKeys = @([Environment]::GetEnvironmentVariables('Process').Keys)
    foreach ($k in $currentKeys) {
        if (-not $Snap.ContainsKey($k)) {
            [Environment]::SetEnvironmentVariable($k, $null, 'Process')
        }
    }
    foreach ($kv in $Snap.GetEnumerator()) {
        [Environment]::SetEnvironmentVariable($kv.Key, $kv.Value, 'Process')
    }
}

$RulePrefix = "solstone-speech-win-$PID-"

try {
    # 1. Host privilege, architecture, and firewall profile guards
    $principal = [Security.Principal.WindowsPrincipal]::new([Security.Principal.WindowsIdentity]::GetCurrent())
    if (-not $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator) -or -not [Environment]::Is64BitProcess) {
        throw 'Elevated 64-bit Administrator session is required'
    }
    $disabledProfiles = @(Get-NetFirewallProfile | Where-Object { $_.Enabled -ne 'True' })
    if ($disabledProfiles.Count -ne 0) {
        throw "All Windows Firewall profiles must be enabled before offline build; disabled: $(($disabledProfiles | ForEach-Object { $_.Name }) -join ', ')"
    }

    $env:Path = [Environment]::GetEnvironmentVariable('Path', 'Machine') + ';' + [Environment]::GetEnvironmentVariable('Path', 'User')
    if ([Environment]::GetEnvironmentVariable('RUSTUP_HOME', 'Machine')) {
        $env:RUSTUP_HOME = [Environment]::GetEnvironmentVariable('RUSTUP_HOME', 'Machine')
    }
    if ([Environment]::GetEnvironmentVariable('CARGO_HOME', 'Machine')) {
        $env:CARGO_HOME = [Environment]::GetEnvironmentVariable('CARGO_HOME', 'Machine')
    }

    # 2. Disjoint fresh roots
    $RepositoryRoot = Full-Path $RepositoryRoot
    $InputsRoot = Full-Path $InputsRoot
    $WorkRoot = Full-Path $WorkRoot
    $OutputRoot = Full-Path $OutputRoot
    $ReportRoot = Full-Path $ReportRoot
    $roots = @($RepositoryRoot, $InputsRoot, $WorkRoot, $OutputRoot, $ReportRoot)
    for ($i = 0; $i -lt $roots.Count; $i++) {
        for ($j = $i + 1; $j -lt $roots.Count; $j++) {
            if ($roots[$i].Equals($roots[$j], [StringComparison]::OrdinalIgnoreCase) -or
                ($roots[$i] + '\').StartsWith($roots[$j] + '\', [StringComparison]::OrdinalIgnoreCase) -or
                ($roots[$j] + '\').StartsWith($roots[$i] + '\', [StringComparison]::OrdinalIgnoreCase)) {
                throw "Build roots must be strictly disjoint: $($roots[$i]) vs $($roots[$j])"
            }
        }
    }
    New-FreshRoot $WorkRoot 'WorkRoot'
    New-FreshRoot $OutputRoot 'OutputRoot'
    New-FreshRoot $ReportRoot 'ReportRoot'

    $git = (Get-Command git.exe -ErrorAction Stop).Source
    $gitRoot = Split-Path (Split-Path $git -Parent) -Parent
    $patchExe = Join-Path $gitRoot 'usr\bin\patch.exe'
    Require-File $patchExe 'Git usr\bin\patch.exe'

    if (-not [string]::IsNullOrWhiteSpace($ExpectedProductCommit)) {
        $head = (& $git --no-replace-objects -C $RepositoryRoot rev-parse HEAD).Trim()
        if ($LASTEXITCODE -ne 0 -or $head -ne $ExpectedProductCommit) {
            throw "Repository HEAD ($head) does not match ExpectedProductCommit ($ExpectedProductCommit)"
        }
        $dirty = & $git --no-replace-objects -C $RepositoryRoot status --porcelain=v1 --untracked-files=all
        if ($LASTEXITCODE -ne 0 -or $dirty) {
            throw "Repository checkout is dirty: $dirty"
        }
    }

    # 3. Verify EVERY pinned Windows ORT 1.25.0, sherpa-onnx, patch, and Indic 37-op input
    $ortInputPins = [ordered]@{
        'win-ort-inputs\onnx-source-faces.tar.gz' = 'dcbc4d828a3848f4ff6413aed5e236f5693e5c0c74fcc0b1fe28ee056c77e911'
        'win-ort-inputs\mirror.tar.gz'            = '3862469c180eef11591bfd9e380f8d568ebaee4148a22002d1edafe6f25f68e2'
        'win-ort-inputs\kleidiai-v1.20.0.tar.gz'  = 'e4b84c369f0f39af1660ac71c30f74038d4b89e1f20dde070bb96398382a111f'
        'win-ort-inputs\cmake.zip'                = '0c4baa40f28b3f8225eb3fdf6946c987b4fe901403b4eaf2fbbd9378100aaa0c'
        'win-ort-inputs\python.zip'               = '4acbed6dd1c744b0376e3b1cf57ce906f9dc9e95e68824584c8099a63025a3c3'
        'win-ort-inputs\protoc.zip'               = '71852a30cf62975358edfcbbff93086e8857a079c8e4d6904881aa968d65c7f9'
        'sherpa-onnx-v2.0.3.tar.gz'               = '40e2ded061e16eda9750a49d1dee78ba308d5c37fc544108d8a660611d3b4c8d'
    }
    $sherpaDepPins = [ordered]@{
        'kaldi-native-fbank-1.23.1.tar.gz'                           = 'c9722d55bf791d591baf6f79c8db8c66b7eeacf3bec59a4ac37864eacf2e8f37'
        'kissfft-febd4caeed32e33ad8b2e0bb5ea77542c40f18ec.zip'       = '497103e664168ebe39580b757adbe616f6cf85a16572af581ca7bc42d0ab13fd'
        'eigen-5.0.1.tar.gz'                                         = 'e9c326dc8c05cd1e044c71f30f1b2e34a6161a3b6ecf445d56b53ff1669e3dec'
        'kaldi_native_io-1.23.2.tar.gz'                              = '8c0eadd3aa2d9cafe62e82c2e3075a57bc41cac7e83f9553671413f07b070426'
        'openfst-1.8.5-2026-07-09.tar.gz'                            = '2ff712a32952fcb01d351121a6bc8ccf4fdc6b2aa06ce8df2b3095dedd518c0e'
        'utf8proc-2.12.0.tar.gz'                                     = 'f564011d38b2888d583d510b08e69ffa15aa117155db1b9b49ef1dfe1fa25111'
        'kaldifst-1.9.0.tar.gz'                                      = '225d8377d1d262e3aedab23558fead106b4cbc83462fb29f1c5e7d9e3b0c14dd'
        'kaldi-decoder-0.4.0.tar.gz'                                 = '078f2ebb9927c19445096549f880b4ac6db14b7eeb263062f50697873901c955'
        'kaldi-hmm-gmm-1.2.1.tar.gz'                                 = '8344681ef464373bab54d548877ffa1cc82c16097e4f0975ce7b497c2e5b6e33'
        'simple-sentencepiece-0.7.tar.gz'                            = '1748a822060a35baa9f6609f84efc8eb54dc0e74b9ece3d82367b7119fdc75af'
        'json-3.12.0.tar.gz'                                         = '4b92eb0c06d10683f7447ce9406cb97cd4b453be18d7279320f7b2f025c10187'
    }
    $cohere = $ComponentVersion -in @('v3', 'v4')
    $features = 'native-sherpa'
    $sherpaDirectory = 'sherpa-onnx-2.0.3'
    $sherpaArchive = 'sherpa-onnx-v2.0.3.tar.gz'
    if ($cohere) {
        $features = 'native-cohere'
        $sherpaDirectory = 'sherpa-onnx-e08581f0079f56b6579d33e36ee4bc92c78fce8f'
        $ortInputPins.Remove($sherpaArchive)
        $sherpaArchive = "$sherpaDirectory.tar.gz"
        $ortInputPins[$sherpaArchive] = '8c8900ec13c4a862713371d669cd8dfac63bbf35d99ec13aa6e03350ab35e98a'
        $sherpaDepPins.Remove('kaldi-decoder-0.4.0.tar.gz')
        $sherpaDepPins['kaldi-decoder-0.6.5.tar.gz'] = '05ff4b0350eb6e18f670d0c78903b3c5dab436e4321dffd90ef14f26ea6d7c85'
        $sherpaDepPins.Remove('kaldi-native-fbank-1.23.1.tar.gz')
        $sherpaDepPins['kaldi-native-fbank-1.24.0.tar.gz'] = 'ac3dd6f752a26833bbd64039ef2e96c3bbbc3499f34e97436523fac755aff6f9'
        $sherpaDepPins.Remove('kaldi-hmm-gmm-1.2.1.tar.gz')
        $sherpaDepPins['kaldi-hmm-gmm-1.4.0.tar.gz'] = '8bf0e2e13fe9f2a8d24ac6cc8ec74baba2e7d97dbe75da6b2733b0733b02d59b'
        $sherpaDepPins.Remove('kaldifst-1.9.0.tar.gz')
        $sherpaDepPins['kaldifst-1.9.2.tar.gz'] = '8007cfde794f6c5e287d0e5e22753c1cf3503c9b02512fbcd6dc5d75e5b41fa2'
        $sherpaDepPins.Remove('openfst-1.8.5-2026-07-09.tar.gz')
        $sherpaDepPins['openfst-1.8.5-2026-11-21.tar.gz'] = '9ea090fd9b17cf4edfbc47ab49f0645d1b70eb48cd21047c1897509c379a9ef1'
    }
    foreach ($kv in $ortInputPins.GetEnumerator()) {
        Assert-Sha (Join-Path $InputsRoot $kv.Key) $kv.Value $kv.Key
    }
    foreach ($kv in $sherpaDepPins.GetEnumerator()) {
        Assert-Sha (Join-Path $InputsRoot ('sherpa-deps\' + $kv.Key)) $kv.Value $kv.Key
    }

    if ($cohere) {
        $opsConfigName = 'speech-v3-required-operators.config'
        $expectedOpsSha = 'b89a1e4d03df329ede6e71d5f4cda954c34c667f56e1454799fe7dbe68f62f77'
    } elseif ($ComponentVersion -eq 'v2') {
        $opsConfigName = 'speech-required-operators.config'
        $expectedOpsSha = 'e249142da73e048fc9958a566ab5750e728f8040e8b48ae60a21f64d40dbbc26'
    } else {
        $opsConfigName = 'indic-required-operators.config'
        $expectedOpsSha = 'aaa4b6adda4024601dba63510716d563a60e3a9c683403d18adea09065354b9f'
    }
    $opsSrc = Join-Path $RepositoryRoot ('core\speech-worker-helper\' + $opsConfigName)
    Assert-Sha $opsSrc $expectedOpsSha $opsConfigName

    $armPatch = Join-Path $RepositoryRoot 'core\distribution\patches\onnxruntime-arm64-fp16-activation.patch'
    Assert-Sha $armPatch '453619afbf05d9005a582ce987f82883c89968a2092cbfa4fc86e08c07f241f8' 'onnxruntime-arm64-fp16-activation.patch'

    if (-not $cohere) {
        $khgPatch = Join-Path $RepositoryRoot 'core\speech-worker-helper\patches\kaldi-hmm-gmm-msvc-md.patch'
        Assert-Sha $khgPatch '961bdde21ee6491fe5eba6733dd27a68fecd0f416597172ee047e038176791ec' 'kaldi-hmm-gmm-msvc-md.patch'
    }
    # 4. Locate MSVC x64 + ARM64 tools, Rust toolchain, and pre-fetch Rust targets/crates BEFORE firewall deny
    $vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
    Require-File $vswhere 'vswhere.exe'
    $vsInstall = (& $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.ARM64 -property installationPath).Trim()
    if ([string]::IsNullOrWhiteSpace($vsInstall)) {
        throw 'Visual Studio Build Tools with x64 and ARM64 VC tools are required'
    }
    $env:VS170COMNTOOLS = Join-Path $vsInstall "Common7\Tools"
    $vcvars = Join-Path $vsInstall 'VC\Auxiliary\Build\vcvarsall.bat'
    Require-File $vcvars 'vcvarsall.bat'
    $msvcRoot = Get-ChildItem -LiteralPath (Join-Path $vsInstall 'VC\Tools\MSVC') -Directory | Sort-Object Name -Descending | Select-Object -First 1
    if ($null -eq $msvcRoot) { throw 'MSVC toolchain directory missing' }
    $toolBinX64 = Join-Path $msvcRoot.FullName 'bin\Hostx64\x64'
    $toolBinArm64 = Join-Path $msvcRoot.FullName 'bin\Hostx64\arm64'
    $msbuildRoot = Join-Path $vsInstall 'MSBuild\Current\Bin\amd64'
    $msbuild = Join-Path $msbuildRoot 'MSBuild.exe'
    if (-not [IO.File]::Exists($msbuild)) {
        $msbuildRoot = Join-Path $vsInstall 'MSBuild\Current\Bin'
        $msbuild = Join-Path $msbuildRoot 'MSBuild.exe'
    }
    $dumpbin = Join-Path $toolBinX64 'dumpbin.exe'
    $libExe = Join-Path $toolBinX64 'lib.exe'
    $cmdExe = Join-Path $env:SystemRoot 'System32\cmd.exe'
    $tarExe = Join-Path $env:SystemRoot 'System32\tar.exe'

    $helperManifest = Join-Path $RepositoryRoot 'core\speech-worker-helper\Cargo.toml'
    Require-File $helperManifest 'speech-worker-helper Cargo.toml'

    $rustupExe = (Get-Command rustup.exe -ErrorAction Stop).Source
    $cargoExe = (Get-Command cargo.exe -ErrorAction Stop).Source
    Push-Location -LiteralPath $RepositoryRoot
    try {
        $rustcVersionLine = (& rustc.exe --version).Trim()
        Write-Host "Toolchain: VS=$vsInstall MSVC=$($msvcRoot.Name) RUSTC=$rustcVersionLine"
        if ($rustcVersionLine -notmatch 'rustc 1\.97\.1\b') {
            throw "Expected rustc 1.97.1 from rust-toolchain.toml, got: $rustcVersionLine"
        }

        Run-Checked 'Ensure Windows x64 and ARM64 Rust targets' $rustupExe @('target', 'add', 'x86_64-pc-windows-msvc', 'aarch64-pc-windows-msvc')
        Run-Checked 'Cargo fetch speech-worker-helper (--locked)' $cargoExe @(
            'fetch', '--manifest-path', $helperManifest, '--locked',
            '--target', 'x86_64-pc-windows-msvc', '--target', 'aarch64-pc-windows-msvc'
        )
        $rustcExe = (& $rustupExe which rustc).Trim()
        $realCargoExe = (& $rustupExe which cargo).Trim()
    } finally {
        Pop-Location
    }

    # 5. Unpack pinned tools, mirror, ORT 1.25.0 sources, and sherpa-onnx source
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $cmakeRoot = Join-Path $WorkRoot 'tools\cmake'
    $pythonRoot = Join-Path $WorkRoot 'tools\python'
    $protocRoot = Join-Path $WorkRoot 'tools\protoc'
    $mirrorRoot = Join-Path $WorkRoot 'mirror'
    $fbRoot = Join-Path $WorkRoot 'tools\flatbuffers'
    $ortSrcX64 = Join-Path $WorkRoot 'ort-src-x64'
    $ortSrcArm64 = Join-Path $WorkRoot 'ort-src-arm64'
    $sherpaSrc = Join-Path $WorkRoot $sherpaDirectory
    New-Item -ItemType Directory -Path $cmakeRoot, $pythonRoot, $protocRoot, $mirrorRoot, $fbRoot, $ortSrcX64, $ortSrcArm64 -Force | Out-Null

    [IO.Compression.ZipFile]::ExtractToDirectory((Join-Path $InputsRoot 'win-ort-inputs\cmake.zip'), $cmakeRoot)
    [IO.Compression.ZipFile]::ExtractToDirectory((Join-Path $InputsRoot 'win-ort-inputs\python.zip'), $pythonRoot)
    [IO.Compression.ZipFile]::ExtractToDirectory((Join-Path $InputsRoot 'win-ort-inputs\protoc.zip'), $protocRoot)
    Run-Checked 'Extract ORT CMake mirror' $tarExe @('-xzf', (Join-Path $InputsRoot 'win-ort-inputs\mirror.tar.gz'), '-C', $mirrorRoot)

    $kleidiMirror = Join-Path $mirrorRoot 'github.com\ARM-software\kleidiai\archive\refs\tags\v1.20.0.tar.gz'
    if (Test-Path -LiteralPath $kleidiMirror) { throw "Unexpected pre-existing KleidiAI archive in mirror: $kleidiMirror" }
    New-Item -ItemType Directory -Path (Split-Path $kleidiMirror -Parent) -Force | Out-Null
    Copy-Item -LiteralPath (Join-Path $InputsRoot 'win-ort-inputs\kleidiai-v1.20.0.tar.gz') -Destination $kleidiMirror
    Assert-Sha $kleidiMirror 'e4b84c369f0f39af1660ac71c30f74038d4b89e1f20dde070bb96398382a111f' 'mirrored KleidiAI v1.20.0'

    [IO.Compression.ZipFile]::ExtractToDirectory((Join-Path $mirrorRoot 'github.com\google\flatbuffers\archive\refs\tags\v23.5.26.zip'), $fbRoot)

    $cmakeExe = (Get-ChildItem -LiteralPath $cmakeRoot -Filter cmake.exe -Recurse -File | Select-Object -First 1).FullName
    $ctestExe = (Get-ChildItem -LiteralPath $cmakeRoot -Filter ctest.exe -Recurse -File | Select-Object -First 1).FullName
    $pythonExe = (Get-ChildItem -LiteralPath $pythonRoot -Filter python.exe -Recurse -File | Select-Object -First 1).FullName
    $protocExe = (Get-ChildItem -LiteralPath $protocRoot -Filter protoc.exe -Recurse -File | Select-Object -First 1).FullName
    $fbPyDir = (Get-ChildItem -LiteralPath $fbRoot -Directory -Recurse | Where-Object { $_.Name -eq 'flatbuffers' -and [IO.File]::Exists((Join-Path $_.FullName '__init__.py')) } | Select-Object -First 1).Parent.FullName
    $pythonPth = (Get-ChildItem -LiteralPath $pythonRoot -Filter 'python*._pth' -File | Select-Object -First 1).FullName

    Run-Checked 'Extract ORT 1.25.0 source (x64)' $tarExe @('-xzf', (Join-Path $InputsRoot 'win-ort-inputs\onnx-source-faces.tar.gz'), '-C', $ortSrcX64)
    Run-Checked 'Extract ORT 1.25.0 source (arm64)' $tarExe @('-xzf', (Join-Path $InputsRoot 'win-ort-inputs\onnx-source-faces.tar.gz'), '-C', $ortSrcArm64)
    Run-Checked 'Extract sherpa-onnx source' $tarExe @('-xzf', (Join-Path $InputsRoot $sherpaArchive), '-C', $WorkRoot)
    if ($cohere) {
        $adapterPatch = Join-Path $RepositoryRoot 'core\speech-worker-helper\patches\cohere-word-times.patch'
        Assert-Sha $adapterPatch 'da3612df1902b461bcc0a61294ada5691e08293df398345eb712bc5cd695fe4a' 'Cohere word timing patch'
        Run-Checked 'Apply Cohere word timing patch' $git @('-C', $sherpaSrc, 'apply', '--unidiff-zero', $adapterPatch)
    }
    if ($ComponentVersion -eq 'v4') {
        $sessionPatch = Join-Path $RepositoryRoot 'core\speech-worker-helper\patches\ort-session-options.patch'
        Assert-Sha $sessionPatch '7471bb5164734057d71faaa5cd6271f0905aa84f30abf7679ff76c47ed6090ef' 'ONNX Runtime session options patch'
        Run-Checked 'Apply ONNX Runtime session options patch' $git @('-C', $sherpaSrc, 'apply', $sessionPatch)
    }

    # CRITICAL GUARD: remove embedded face/VAD required-operators.config so build.py can ONLY see the selected speech ops config
    foreach ($srcDir in @($ortSrcX64, $ortSrcArm64)) {
        $embeddedFaceCfg = Join-Path $srcDir 'required-operators.config'
        if (Test-Path -LiteralPath $embeddedFaceCfg) {
            Remove-Item -LiteralPath $embeddedFaceCfg -Force
        }
        $dstOps = Join-Path $srcDir $opsConfigName
        Copy-Item -LiteralPath $opsSrc -Destination $dstOps
        Assert-Sha $dstOps $expectedOpsSha "staged $opsConfigName in $srcDir"
    }

    # Apply and verify ARM64 ORT FP16 activation patch preimage -> postimage
    $providerCmake = Join-Path $ortSrcArm64 'cmake\onnxruntime_providers_cpu.cmake'
    Assert-Sha $providerCmake '692191f92bfa9ad356875780c59c664de53aebce90e449fba619ec1ae71c44dc' 'ARM64 ORT provider cmake preimage'
    Run-Checked 'Apply ARM64 FP16 activation patch' $patchExe @(
        '--binary', '--batch', '--forward', '--fuzz=0', '-p1',
        '-d', $ortSrcArm64.Replace('\', '/'),
        '--input', $armPatch.Replace('\', '/')
    )
    Assert-Sha $providerCmake 'f3ecaa6f0a9d61b22a36a7fd71c05f1c96649aff145e9da4380967e339a4c0d4' 'ARM64 ORT provider cmake postimage'

    # 6. Full outbound firewall deny census covering ORT + sherpa-onnx + Cargo/Rust build tools
    Add-Tool 'archive/cmake.exe' $cmakeExe
    Add-Tool 'archive/ctest.exe' $ctestExe
    Add-Tool 'archive/python.exe' $pythonExe
    Add-Tool 'archive/protoc.exe' $protocExe
    foreach ($f in Get-ChildItem -LiteralPath $toolBinX64 -Filter '*.exe' -File) { Add-Tool ('msvc-x64/' + $f.Name.ToLowerInvariant()) $f.FullName }
    foreach ($f in Get-ChildItem -LiteralPath $toolBinArm64 -Filter '*.exe' -File) { Add-Tool ('msvc-arm64/' + $f.Name.ToLowerInvariant()) $f.FullName }
    Add-Tool 'msbuild/MSBuild.exe' $msbuild
    $mbIdx = 0
    foreach ($f in Get-ChildItem -LiteralPath (Split-Path $msbuildRoot -Parent) -Filter '*.exe' -Recurse -File) {
        if ($f.FullName -ne $msbuild) { $mbIdx += 1; Add-Tool ("msbuild/child-$mbIdx.exe") $f.FullName }
    }
    Add-Tool 'windows/cmd.exe' $cmdExe
    Add-Tool 'windows/powershell.exe' (Get-Process -Id $PID).Path
    Add-Tool 'windows/git.exe' $git
    $gitBackend = Join-Path $gitRoot 'mingw64\bin\git.exe'
    if ([IO.File]::Exists($gitBackend)) { Add-Tool 'windows/git-backend.exe' $gitBackend }
    Add-Tool 'windows/patch.exe' $patchExe
    foreach ($f in Get-ChildItem -LiteralPath (Join-Path $gitRoot 'mingw64\libexec\git-core') -Filter 'git*.exe' -File -ErrorAction SilentlyContinue) {
        Add-Tool ('git-core/' + $f.Name.ToLowerInvariant()) $f.FullName
    }
    Add-Tool 'rust/cargo-shim.exe' $cargoExe
    Add-Tool 'rust/cargo.exe' $realCargoExe
    Add-Tool 'rust/rustc.exe' $rustcExe

    $sortedLabels = @($Programs.Keys)
    [Array]::Sort($sortedLabels, [StringComparer]::Ordinal)
    foreach ($label in $sortedLabels) {
        $rname = "$RulePrefix$([Guid]::NewGuid().ToString('N'))"
        $null = New-NetFirewallRule -DisplayName $rname -Direction Outbound -Action Block -Program $Programs[$label] -Profile Any -Protocol Any -LocalAddress Any -RemoteAddress Any -LocalPort Any -RemotePort Any
        $FirewallRules.Add($rname)
    }
    Write-Host "OFFLINE_FIREWALL_DENY_ACTIVE rules=$($FirewallRules.Count)"

    # 7. Build controlled offline CPU ORT 1.25.0 (x64 & ARM64)
    $commonOrtDefines = @(
        "CMAKE_GENERATOR_INSTANCE=$vsInstall",
        'CMAKE_MSVC_RUNTIME_LIBRARY=MultiThreadedDLL',
        'onnxruntime_USE_TELEMETRY=OFF',
        'onnxruntime_BUILD_UNIT_TESTS=OFF',
        'onnxruntime_USE_CUDA=OFF',
        'onnxruntime_USE_TENSORRT=OFF',
        'onnxruntime_USE_DML=OFF',
        'onnxruntime_USE_ROCM=OFF',
        'onnxruntime_USE_OPENVINO=OFF',
        'onnxruntime_USE_XNNPACK=OFF'
    )
    $commonCacheChecks = @(
        'onnxruntime_BUILD_SHARED_LIB=ON',
        'onnxruntime_REDUCED_OPS_BUILD=ON',
        'onnxruntime_DISABLE_CONTRIB_OPS=ON',
        'onnxruntime_DISABLE_ML_OPS=ON',
        'onnxruntime_USE_TELEMETRY=OFF',
        'onnxruntime_BUILD_UNIT_TESTS=OFF',
        'CMAKE_MSVC_RUNTIME_LIBRARY=MultiThreadedDLL',
        'onnxruntime_USE_CUDA=OFF',
        'onnxruntime_USE_TENSORRT=OFF',
        'onnxruntime_USE_DML=OFF',
        'onnxruntime_USE_ROCM=OFF',
        'onnxruntime_USE_OPENVINO=OFF',
        'onnxruntime_USE_XNNPACK=OFF'
    )

    $baseEnv = Save-ProcessEnv

    $x64OpsPath = Join-Path $ortSrcX64 $opsConfigName
    Assert-Sha $x64OpsPath $expectedOpsSha "x64 $opsConfigName pre-build"
    [IO.File]::WriteAllText($pythonPth, "python312.zip`n.`n$(Join-Path $ortSrcX64 'tools/ci_build')`n$(Join-Path $ortSrcX64 'tools/python')`n$fbPyDir`n", $utf8)
    foreach ($name in @('CL','_CL_','CFLAGS','CXXFLAGS','CPPFLAGS','LDFLAGS','CMAKE_TOOLCHAIN_FILE','CMAKE_GENERATOR','CMAKE_GENERATOR_PLATFORM','CMAKE_GENERATOR_TOOLSET','PYTHONHOME','PYTHONPATH')) { Remove-Item ('Env:\' + $name) -ErrorAction SilentlyContinue }
    $x64BuildArgs = @(
        (Join-Path $ortSrcX64 'tools\ci_build\build.py'),
        '--build_dir', (Join-Path $ortSrcX64 'build\Windows'),
        '--config', 'Release',
        '--update', '--build', '--skip_tests', '--skip_submodule_sync', '--parallel', '12',
        '--build_shared_lib',
        '--include_ops_by_config', $x64OpsPath,
        '--disable_contrib_ops', '--disable_ml_ops',
        '--path_to_protoc_exe', $protocExe,
        '--cmake_path', $cmakeExe,
        '--ctest_path', $ctestExe,
        '--cmake_generator', 'Visual Studio 17 2022',
        '--cmake_deps_mirror_dir', $mirrorRoot,
        '--cmake_extra_defines'
    ) + $commonOrtDefines + @("Python3_EXECUTABLE=$pythonExe", "GIT_EXECUTABLE=$git", "Patch_EXECUTABLE=$patchExe", "CMAKE_MAKE_PROGRAM=$msbuild")
    Run-Checked 'Build controlled CPU ORT 1.25.0 (x64)' $pythonExe $x64BuildArgs

    Restore-ProcessEnv $baseEnv
    $armOpsPath = Join-Path $ortSrcArm64 $opsConfigName
    Assert-Sha $armOpsPath $expectedOpsSha "arm64 $opsConfigName pre-build"
    [IO.File]::WriteAllText($pythonPth, "python312.zip`n.`n$(Join-Path $ortSrcArm64 'tools/ci_build')`n$(Join-Path $ortSrcArm64 'tools/python')`n$fbPyDir`n", $utf8)
    Import-VcEnv $vcvars $cmdExe 'x64_arm64' 'ARM64 vcvars environment'
    foreach ($name in @('CL','_CL_','CFLAGS','CXXFLAGS','CPPFLAGS','LDFLAGS','CMAKE_TOOLCHAIN_FILE','CMAKE_GENERATOR','CMAKE_GENERATOR_PLATFORM','CMAKE_GENERATOR_TOOLSET','PYTHONHOME','PYTHONPATH')) { Remove-Item ('Env:\' + $name) -ErrorAction SilentlyContinue }
    $env:PATH = $toolBinArm64 + ';' + (Join-Path $gitRoot 'usr\bin') + ';' + (Split-Path $cmakeExe -Parent) + ';' + $env:PATH
    $armBuildArgs = @(
        (Join-Path $ortSrcArm64 'tools\ci_build\build.py'),
        '--build_dir', (Join-Path $ortSrcArm64 'build\Windows'),
        '--config', 'Release',
        '--update', '--build', '--skip_tests', '--skip_submodule_sync', '--parallel', '12',
        '--arm64',
        '--build_shared_lib',
        '--include_ops_by_config', $armOpsPath,
        '--disable_contrib_ops', '--disable_ml_ops',
        '--path_to_protoc_exe', $protocExe,
        '--cmake_path', $cmakeExe,
        '--ctest_path', $ctestExe,
        '--cmake_generator', 'Visual Studio 17 2022',
        '--cmake_deps_mirror_dir', $mirrorRoot,
        '--cmake_extra_defines'
    ) + $commonOrtDefines + @(
        'onnxruntime_USE_KLEIDIAI=ON',
        'onnxruntime_USE_QMX_KLEIDIAI_COEXIST=OFF',
        "Python3_EXECUTABLE=$pythonExe",
        "GIT_EXECUTABLE=$git",
        "Patch_EXECUTABLE=$patchExe",
        "CMAKE_MAKE_PROGRAM=$msbuild"
    )
    Run-Checked 'Build controlled CPU ORT 1.25.0 (arm64)' $pythonExe $armBuildArgs
    Restore-ProcessEnv $baseEnv

    $x64Cache = Join-Path $ortSrcX64 'build\Windows\Release\CMakeCache.txt'
    $armCache = Join-Path $ortSrcArm64 'build\Windows\Release\CMakeCache.txt'
    Assert-CMakeCache $x64Cache $commonCacheChecks 'x64'
    Assert-CMakeCache $armCache ($commonCacheChecks + @('onnxruntime_USE_KLEIDIAI=ON', 'onnxruntime_USE_QMX_KLEIDIAI_COEXIST=OFF')) 'arm64'
    $kleidiProj = @(Get-ChildItem -LiteralPath (Join-Path $ortSrcArm64 'build\Windows\Release') -Recurse -File -Filter 'kleidiai.vcxproj')
    if ($kleidiProj.Count -ne 1) { throw "Expected 1 kleidiai.vcxproj in ARM64 ORT build, found $($kleidiProj.Count)" }
    Copy-Item -LiteralPath $x64Cache -Destination (Join-Path $ReportRoot 'ort-x64-CMakeCache.txt')
    Copy-Item -LiteralPath $armCache -Destination (Join-Path $ReportRoot 'ort-arm64-CMakeCache.txt')

    # 8. Build sherpa-onnx static libs + solstone-speech-worker.exe + speech_eval_driver.exe (x64 & ARM64)
    $ortInc = Join-Path $ortSrcX64 'include\onnxruntime\core\session'
    Require-File (Join-Path $ortInc 'onnxruntime_c_api.h') 'ORT 1.25.0 C API header'

    $receipt = [ordered]@{
        schema = 'solstone.speech-windows-build-receipt.v1'
        builder_host = $BuilderHost
        product_commit = $ExpectedProductCommit
        rustc_version = $rustcVersionLine
        msvc_version = $msvcRoot.Name
        ort_version = '1.25.0'
        ort_commit = '7a71bc575b189cdedea7fa2c0f87389f870bd10e'
        component_version = $ComponentVersion
        ops_config_name = $opsConfigName
        ops_config_sha256 = $expectedOpsSha
        indic_ops_config_sha256 = $expectedOpsSha
        firewall_denied_tools_count = $FirewallRules.Count
        cmake_cache_sha256 = [ordered]@{
            windows_x86_64 = (Sha $x64Cache)
            windows_aarch64 = (Sha $armCache)
        }
        targets = [ordered]@{}
    }

    $targetSpecs = @(
        @{ id = 'windows-x86_64'; vs_arch = 'x64'; vcvars_arch = 'x64'; lib_mach = 'X64'; rust_target = 'x86_64-pc-windows-msvc'; expected_pe = '0x8664'; ort_src = $ortSrcX64 },
        @{ id = 'windows-aarch64'; vs_arch = 'ARM64'; vcvars_arch = 'x64_arm64'; lib_mach = 'ARM64'; rust_target = 'aarch64-pc-windows-msvc'; expected_pe = '0xaa64'; ort_src = $ortSrcArm64 }
    )

    foreach ($t in $targetSpecs) {
        $tid = $t.id
        $ortDlls = @(Get-ChildItem -LiteralPath (Join-Path $t.ort_src 'build\Windows\Release') -Filter 'onnxruntime.dll' -Recurse -File)
        if ($ortDlls.Count -ne 1) { throw "Expected 1 onnxruntime.dll for $tid, found $($ortDlls.Count)" }
        $ortDll = $ortDlls[0].FullName

        # Create zero-import stub .lib so sherpa-onnx CMake configures without adding a static onnxruntime.dll import
        $stubDir = Join-Path $WorkRoot "ort-stub-$tid"
        New-Item -ItemType Directory -Path $stubDir -Force | Out-Null
        $emptyDef = Join-Path $stubDir 'onnxruntime.def'
        [IO.File]::WriteAllText($emptyDef, "LIBRARY onnxruntime`r`nEXPORTS`r`n", [Text.Encoding]::ASCII)
        $ortStubLib = Join-Path $stubDir 'onnxruntime.lib'
        $targetLibExe = if ($tid -eq 'windows-aarch64') { Join-Path $toolBinArm64 'lib.exe' } else { $libExe }
        Run-Checked "Create zero-import ORT stub lib ($tid)" $targetLibExe @('/NOLOGO', "/MACHINE:$($t.lib_mach)", "/DEF:$emptyDef", "/OUT:$ortStubLib")

        $sherpaBuild = Join-Path $WorkRoot "sherpa-build-$tid"
        New-Item -ItemType Directory -Path $sherpaBuild -Force | Out-Null
        Copy-Item -Path (Join-Path $InputsRoot 'sherpa-deps\*') -Destination $sherpaBuild

        $env:SHERPA_ONNXRUNTIME_INCLUDE_DIR = $ortInc.Replace('\', '/')
        $env:SHERPA_ONNXRUNTIME_LIB_DIR = $stubDir.Replace('\', '/')

        $sherpaCmakeArgs = @(
            "-DCMAKE_GENERATOR_INSTANCE=$vsInstall",
            '-S', $sherpaSrc, '-B', $sherpaBuild,
            '-G', 'Visual Studio 17 2022', '-A', $t.vs_arch,
            '-DCMAKE_MSVC_RUNTIME_LIBRARY=MultiThreadedDLL',
            "-DPython3_EXECUTABLE=$pythonExe",
            "-Dlocation_onnxruntime_lib2=$($ortStubLib.Replace('\', '/'))",
            '-DBUILD_SHARED_LIBS=OFF',
            '-DSHERPA_ONNX_ENABLE_C_API=ON',
            '-DSHERPA_ONNX_ENABLE_BINARY=OFF',
            '-DSHERPA_ONNX_BUILD_C_API_EXAMPLES=OFF',
            '-DSHERPA_ONNX_ENABLE_TTS=OFF',
            '-DSHERPA_ONNX_ENABLE_SPEAKER_DIARIZATION=OFF',
            '-DSHERPA_ONNX_ENABLE_WEBSOCKET=OFF',
            '-DSHERPA_ONNX_ENABLE_PORTAUDIO=OFF',
            '-DSHERPA_ONNX_ENABLE_PYTHON=OFF',
            '-DSHERPA_ONNX_ENABLE_TESTS=OFF',
            '-DSHERPA_ONNX_ENABLE_GPU=OFF',
            '-DSHERPA_ONNX_ENABLE_DIRECTML=OFF',
            '-DSHERPA_ONNX_USE_STATIC_CRT=OFF',
            '-DSHERPA_ONNX_USE_PRE_INSTALLED_ONNXRUNTIME_IF_AVAILABLE=ON',
            '-DCMAKE_CXX_FLAGS=/DWIN32 /D_WINDOWS /GR /EHsc /DORT_API_MANUAL_INIT'
        )
        # First configure unpacks FetchContent sources from local archives only
        Run-Checked "Configure sherpa-onnx offline ($tid)" $cmakeExe $sherpaCmakeArgs

        if (-not $cohere) {
            $khgDir = Join-Path $sherpaBuild '_deps\kaldi_hmm_gmm-src'
            $khgCmake = Join-Path $khgDir 'CMakeLists.txt'
            Assert-Sha $khgCmake '7b68f5f90159cce557247ad27180b7c58cbd27af2c8dd9ecf29e167a8016de51' "kaldi-hmm-gmm CMakeLists.txt preimage ($tid)"
            Run-Checked "Apply kaldi-hmm-gmm /MT->/MD patch ($tid)" $patchExe @(
                '--binary', '--batch', '--forward', '--fuzz=0', '-p1',
                '-d', $khgDir.Replace('\', '/'),
                '--input', $khgPatch.Replace('\', '/')
            )
            Assert-Sha $khgCmake '72ba6f3395a050f90dc5c2ce0679a4aef2a09dd31d318e49f614022d4b9a90df' "kaldi-hmm-gmm CMakeLists.txt postimage ($tid)"
            Run-Checked "Reconfigure sherpa-onnx after /MD patch ($tid)" $cmakeExe $sherpaCmakeArgs
        }
        Run-Checked "Build sherpa-onnx-c-api ($tid)" $cmakeExe @('--build', $sherpaBuild, '--config', 'Release', '--target', 'sherpa-onnx-c-api', '--parallel', '12')

        $cargoTargetDir = Join-Path $WorkRoot "cargo-target-$tid"
        $batch = Join-Path $WorkRoot "cargo-$tid.cmd"
        if ($tid -eq 'windows-x86_64') {
            $vcvarsLine = "call `"$vcvars`" x64 >nul`r`nif errorlevel 1 exit /b %errorlevel%"
        } else {
            # Leave LIB/INCLUDE/VCToolsInstallDir clean so rustc + cc-rs natively select
            # x64 MSVC for host build scripts/proc-macros and ARM64 MSVC for target binaries.
            $vcvarsLine = "set `"LIB=`"`r`nset `"INCLUDE=`"`r`nset `"LIBPATH=`"`r`nset `"VCToolsInstallDir=`"`r`nset `"VCINSTALLDIR=`"`r`nset `"WindowsSdkDir=`""
        }
        $batchText = @"
@echo off
cd /d "$RepositoryRoot"
$vcvarsLine
set "SOLSTONE_SHERPA_SOURCE_DIR=$sherpaSrc"
set "SOLSTONE_SHERPA_BUILD_DIR=$sherpaBuild"
set "SOLSTONE_ORT_INCLUDE_DIR=$ortInc"
set "CARGO_TARGET_DIR=$cargoTargetDir"
set "RUSTFLAGS="
set "CARGO_ENCODED_RUSTFLAGS="
cargo build --manifest-path "$helperManifest" --target $($t.rust_target) --release --locked --offline --features $features --bins
exit /b %errorlevel%
"@
        [IO.File]::WriteAllText($batch, $batchText, [Text.Encoding]::ASCII)
        Run-Checked "Build solstone-speech-worker.exe + speech_eval_driver.exe ($tid)" $cmdExe @('/d', '/s', '/c', ('"' + $batch + '"'))

        $tOut = Join-Path $OutputRoot $tid
        New-Item -ItemType Directory -Path $tOut -Force | Out-Null
        $workerOut = Join-Path $tOut 'solstone-speech-worker.exe'
        $driverOut = Join-Path $tOut 'speech_eval_driver.exe'
        $ortOut = Join-Path $tOut 'onnxruntime.dll'
        Copy-Item -LiteralPath (Join-Path $cargoTargetDir "$($t.rust_target)\release\solstone-speech-worker.exe") -Destination $workerOut
        Copy-Item -LiteralPath (Join-Path $cargoTargetDir "$($t.rust_target)\release\speech_eval_driver.exe") -Destination $driverOut
        Copy-Item -LiteralPath $ortDll -Destination $ortOut

        # 9. PE machine, dumpbin /dependents, and binary string verification on BOTH worker & ORT DLL
        $savedDumpPath = $env:PATH
        $env:PATH = $toolBinX64 + ';' + $savedDumpPath
        $peInfo = [ordered]@{}
        foreach ($binPath in @($workerOut, $ortOut, $driverOut)) {
            $bname = [IO.Path]::GetFileName($binPath)
            $pe = Pe-Machine $binPath
            if ($pe -ne $t.expected_pe) { throw "$tid $bname PE machine is $pe, expected $($t.expected_pe)" }
            $depsRaw = (& $dumpbin /dependents $binPath 2>&1 | Out-String)
            if ($LASTEXITCODE -ne 0) { throw "dumpbin /dependents failed on $binPath" }
            [IO.File]::WriteAllText((Join-Path $ReportRoot "$tid-$bname-dependents.txt"), $depsRaw, $utf8)
            $forbid = @($depsRaw -split "`r?`n" | Where-Object { $_ -match '(?i)(cuda|nvcuda|cudart|cublas|cudnn|nvrtc|vulkan|opencl|tensorrt|directml|mkl|dnnl|1ds)' })
            if ($forbid.Count -ne 0) { throw "$tid $bname has forbidden imports: $($forbid -join '; ')" }
            if ($bname -eq 'solstone-speech-worker.exe' -and $depsRaw -match '(?i)onnxruntime\.dll') {
                throw "$tid solstone-speech-worker.exe must NOT statically import onnxruntime.dll"
            }
            $depList = @($depsRaw -split "`r?`n" | ForEach-Object { $_.Trim() } | Where-Object { $_ -match '^[A-Za-z0-9._-]+\.dll$' })
            $peInfo[$bname] = [ordered]@{
                bytes = [long](Get-Item -LiteralPath $binPath).Length
                sha256 = (Sha $binPath)
                pe_machine = $pe
                dependents = $depList
            }
        }
        $env:PATH = $savedDumpPath

        # Verify ORT 1.25.0 version string and record binary marker census
        $ortAscii = [Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes($ortOut))
        $hasVersion125 = $ortAscii.Contains('1.25.0')
        if (-not $hasVersion125) { throw "$tid onnxruntime.dll missing version string 1.25.0" }
        $hasCommitId = $ortAscii.Contains('7a71bc5')
        $hasKleidi = ($tid -eq 'windows-aarch64') -and ($ortAscii.IndexOf('kleidiai', [StringComparison]::OrdinalIgnoreCase) -ge 0 -or $ortAscii.IndexOf('kai_', [StringComparison]::OrdinalIgnoreCase) -ge 0)
        $markerCensus = [ordered]@{}
        foreach ($marker in @('mkl_', 'mkldnn', 'dnnl_', 'WindowsTelemetry', 'TraceLogging')) {
            $markerCensus[$marker] = ([regex]::Matches($ortAscii, [regex]::Escape($marker), [Text.RegularExpressions.RegexOptions]::IgnoreCase)).Count
        }
        $receipt.targets[$tid] = [ordered]@{
            pe_machine = $t.expected_pe
            ort_has_version_1_25_0 = $hasVersion125
            ort_has_commit_7a71bc5 = $hasCommitId
            ort_source_archive_sha256 = 'dcbc4d828a3848f4ff6413aed5e236f5693e5c0c74fcc0b1fe28ee056c77e911'
            ort_has_kleidiai_marker = $hasKleidi
            ort_marker_census = $markerCensus
            binaries = $peInfo
        }
    }

    $receiptPath = Join-Path $ReportRoot 'windows-build-receipt.json'
    [IO.File]::WriteAllText($receiptPath, ($receipt | ConvertTo-Json -Depth 10), $utf8)
    Write-Host "SPEECH_WINDOWS_BUILD_OK receipt=$receiptPath"
} finally {
    Clear-Denies
    $remaining = @(Get-NetFirewallRule -DisplayName ($RulePrefix + '*') -ErrorAction SilentlyContinue)
    if ($remaining.Count -ne 0) {
        throw "Offline build firewall cleanup incomplete: $($remaining.Count) rules remaining"
    }
    Write-Host 'SPEECH_WINDOWS_FIREWALL_REMAINING=0'
}
