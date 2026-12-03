#Requires -Version 7.0
<#
.SYNOPSIS
Install the release NSIS package and exercise the local dashboard on a disposable GitHub-hosted Windows runner.
.PARAMETER Installer
Path to the NSIS setup executable.
.PARAMETER OutDir
New evidence directory; by default, a new directory under RUNNER_TEMP.
#>
param(
    [Parameter(Mandatory)] [string] $Installer,
    [string] $OutDir
)

$ErrorActionPreference = 'Stop'

function Get-WebView2Version {
    # Microsoft's Evergreen Runtime product ID and documented registry locations.
    $product = '{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}'
    foreach ($key in @(
        "HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\$product",
        "HKLM:\SOFTWARE\Microsoft\EdgeUpdate\Clients\$product",
        "HKCU:\Software\Microsoft\EdgeUpdate\Clients\$product"
    )) {
        $raw = Get-ItemPropertyValue -LiteralPath $key -Name pv -ErrorAction SilentlyContinue
        $version = $null
        if ([version]::TryParse($raw, [ref]$version) -and $version.Major -ge 101 -and $version.Revision -ge 0) {
            return $version.ToString()
        }
    }
    throw 'Microsoft Edge WebView2 Evergreen Runtime 101 or newer is required before installing on this runner.'
}

function Start-Dashboard($Exe, $SessionRoot, $Evidence) {
    $previous = @{}
    try {
        foreach ($name in 'APPDATA', 'LOCALAPPDATA', 'TEMP', 'TMP', 'WEBVIEW2_USER_DATA_FOLDER') {
            $directory = Join-Path $SessionRoot $name
            New-Item -ItemType Directory -Path $directory | Out-Null
            $previous[$name] = [Environment]::GetEnvironmentVariable($name, 'Process')
            [Environment]::SetEnvironmentVariable($name, $directory, 'Process')
        }
        foreach ($name in 'MUSE_HUB_TEST_URL', 'MUSE_HUB_TEST_DRIVER') {
            $previous[$name] = [Environment]::GetEnvironmentVariable($name, 'Process')
            [Environment]::SetEnvironmentVariable($name, $null, 'Process')
        }
        return Start-Process -FilePath $Exe -WorkingDirectory $SessionRoot -NoNewWindow -PassThru `
            -RedirectStandardOutput (Join-Path $Evidence 'native.stdout.log') `
            -RedirectStandardError (Join-Path $Evidence 'native.stderr.log')
    }
    finally {
        foreach ($name in $previous.Keys) {
            [Environment]::SetEnvironmentVariable($name, $previous[$name], 'Process')
        }
    }
}

if (-not $IsWindows -or $env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted') {
    throw 'Package installation is only supported on disposable GitHub-hosted Windows runners.'
}
if (-not $env:RUNNER_TEMP -or -not (Test-Path -LiteralPath $env:RUNNER_TEMP -PathType Container)) {
    throw 'RUNNER_TEMP must point to the runner temporary directory.'
}
$setup = Get-Item -LiteralPath $Installer
if ($setup -isnot [IO.FileInfo] -or $setup.Extension -ine '.exe') {
    throw "Not an NSIS setup executable: $Installer"
}
if (-not $OutDir) {
    $OutDir = Join-Path $env:RUNNER_TEMP "muse-package-windows-$([guid]::NewGuid())"
}
$evidence = (New-Item -ItemType Directory -Path $OutDir).FullName
$result = [ordered]@{ status = 'failed'; scope = 'Installed local dashboard only; no Muse authentication' }
$sessionRoot = $appData = $setupProcess = $app = $null
$ownsAppData = $false
try {
    $result.webview2_version = Get-WebView2Version
    # Tauri's app_local_data_dir uses the LocalAppData known folder, not LOCALAPPDATA.
    # Never launch against pre-existing data; this directory is unique to the fresh CI account.
    $knownFolder = [Environment]::GetFolderPath('LocalApplicationData')
    if (-not $knownFolder) { throw 'Windows LocalAppData known folder could not be resolved.' }
    $appData = Join-Path $knownFolder 'com.musehub.desktop'
    if (Test-Path -LiteralPath $appData) { throw 'Refusing to reuse existing Muse Hub app data.' }
    foreach ($hive in 'HKCU:', 'HKLM:', 'HKLM:\SOFTWARE\WOW6432Node') {
        $base = if ($hive -like '*WOW6432Node') { $hive } else { "$hive\SOFTWARE" }
        if (Test-Path -LiteralPath "$base\Microsoft\Windows\CurrentVersion\Uninstall\Muse Hub") {
            throw 'Refusing to replace a pre-existing Muse Hub installation.'
        }
    }

    $sessionRoot = (New-Item -ItemType Directory -Path (
        Join-Path $env:RUNNER_TEMP "muse-package-session-$([guid]::NewGuid())")).FullName
    $installDir = Join-Path $sessionRoot 'installed'
    # Tauri v2.13 NSIS defaults to CurrentUser; /NS skips shortcuts. NSIS requires
    # /D=absolute path last and unquoted, even when the path contains spaces.
    $setupProcess = Start-Process -FilePath $setup.FullName -WorkingDirectory $sessionRoot `
        -ArgumentList "/S /NS /D=$installDir" -PassThru `
        -RedirectStandardOutput (Join-Path $evidence 'installer.stdout.log') `
        -RedirectStandardError (Join-Path $evidence 'installer.stderr.log')
    if (-not $setupProcess.WaitForExit(300000)) { throw 'Silent NSIS installation timed out.' }
    $result.installer_exit_code = $setupProcess.ExitCode
    if ($setupProcess.ExitCode -ne 0) { throw "NSIS installer exited with $($setupProcess.ExitCode)." }
    $exe = Join-Path $installDir 'muse-hub-desktop.exe'
    if (-not (Test-Path -LiteralPath $exe -PathType Leaf)) { throw "Installed executable not found: $exe" }
    $result.installed_executable = 'muse-hub-desktop.exe'

    if (Test-Path -LiteralPath $appData) { throw 'Unexpected app data before dashboard launch.' }
    $ownsAppData = $true
    $app = Start-Dashboard $exe $sessionRoot $evidence
    $clock = [Diagnostics.Stopwatch]::StartNew()
    do {
        $app.Refresh()
        if ($app.HasExited) { throw "Application exited before dashboard readiness: $($app.ExitCode)." }
        $handle = $app.MainWindowHandle
        if ($handle -ne [IntPtr]::Zero -and $app.MainWindowTitle -ceq 'Muse Hub' -and $app.Responding) {
            $result.dashboard = @{ title = 'Muse Hub'; visible = $true; responsive = $true }
            break
        }
        Start-Sleep -Milliseconds 250
    } while ($clock.Elapsed.TotalSeconds -lt 75)
    if (-not $result.dashboard) { throw 'Timed out waiting for a visible and responsive Muse Hub dashboard.' }
    if (-not $app.CloseMainWindow()) { throw 'Could not request dashboard close via CloseMainWindow.' }
    $result.shutdown = 'CloseMainWindow'
    if (-not $app.WaitForExit(30000)) { throw 'Dashboard did not exit after CloseMainWindow.' }
    $result.exit_code = $app.ExitCode
    if ($app.ExitCode -ne 0) { throw "Application exited with $($app.ExitCode)." }
    $result.status = 'passed'
}
catch {
    $result.error = $_.Exception.Message
}
finally {
    $cleanupFailures = @()
    foreach ($process in @($app, $setupProcess)) {
        try {
            if ($null -ne $process -and -not $process.HasExited) {
                $process.Kill($true) # This exact launched process and its descendants only.
                if (-not $process.WaitForExit(8000)) { throw 'Launched process survived cleanup.' }
            }
        }
        catch { $cleanupFailures += $_.Exception.Message }
        finally { if ($null -ne $process) { $process.Dispose() } }
    }
    # Only remove the generated session tree and this run's fresh app-specific data.
    # NSIS registration belongs to the disposable runner and is not exported as evidence.
    $cleanupDirs = @($sessionRoot)
    if ($ownsAppData) { $cleanupDirs += $appData }
    foreach ($directory in $cleanupDirs) {
        try {
            if ($directory -and (Test-Path -LiteralPath $directory)) {
                $item = Get-Item -LiteralPath $directory -Force
                if ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) { throw "Refusing to clean a linked directory: $directory" }
                Remove-Item -LiteralPath $directory -Recurse -Force
            }
        }
        catch { $cleanupFailures += $_.Exception.Message }
    }
    $result.cleanup_errors = $cleanupFailures
    if ($cleanupFailures.Count) { $result.status = 'failed' }
    $summary = $result | ConvertTo-Json -Depth 4
    Set-Content -LiteralPath (Join-Path $evidence 'result.json') -Value $summary -Encoding utf8
    Write-Output $summary
}
if ($result.status -ne 'passed') { exit 1 }
