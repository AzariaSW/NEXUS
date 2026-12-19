$ErrorActionPreference = "Stop"

$installDir = Join-Path $env:LOCALAPPDATA "Programs\NEXUS"
$sourceExe = Join-Path $PSScriptRoot "..\nexus.exe"
$destinationExe = Join-Path $installDir "nexus.exe"

try {
    Write-Host ""
    Write-Host "Preparing NEXUS installation..." -ForegroundColor Cyan

    # Stage 1: Verify executable
    Write-Progress -Activity "Installing NEXUS" `
        -Status "Checking installation files..." -PercentComplete 10

    if (-not (Test-Path $sourceExe -PathType Leaf)) {
        throw "nexus.exe was not found beside the installer folder."
    }

    # Stage 2: Create installation directory
    Write-Progress -Activity "Installing NEXUS" `
        -Status "Preparing installation directory..." -PercentComplete 30

    New-Item -ItemType Directory -Path $installDir -Force | Out-Null

    # Stage 3: Copy executable
    Write-Progress -Activity "Installing NEXUS" `
        -Status "Copying NEXUS compiler..." -PercentComplete 55

    Copy-Item -Path $sourceExe -Destination $destinationExe -Force

    # Stage 4: Configure PATH
    Write-Progress -Activity "Installing NEXUS" `
        -Status "Configuring environment variables..." -PercentComplete 75

    $userPath = [Environment]::GetEnvironmentVariable("Path", "User")

    if ([string]::IsNullOrWhiteSpace($userPath)) {
        $userPath = ""
    }

    $pathEntries = @($userPath -split ";" | Where-Object { $_ })

    $alreadyPresent = $pathEntries | Where-Object {
        $_.TrimEnd("\") -ieq $installDir.TrimEnd("\")
    }

    if (-not $alreadyPresent) {
        $newUserPath = if ($userPath) {
            "$userPath;$installDir"
        } else {
            $installDir
        }

        [Environment]::SetEnvironmentVariable("Path", $newUserPath, "User")
    }

    # Update current process PATH
    if (-not ($env:Path -split ";" | Where-Object {
        $_.TrimEnd("\") -ieq $installDir.TrimEnd("\")
    })) {
        $env:Path = "$env:Path;$installDir"
    }

    # Stage 5: Verify installation
    Write-Progress -Activity "Installing NEXUS" `
        -Status "Verifying installation..." -PercentComplete 90

    $version = & $destinationExe --version

    if ($LASTEXITCODE -ne 0) {
        throw "NEXUS was copied, but version verification failed."
    }

    Write-Progress -Activity "Installing NEXUS" `
        -Status "Installation complete!" -PercentComplete 100

    Start-Sleep -Milliseconds 500
    Write-Progress -Activity "Installing NEXUS" -Completed

    Write-Host ""
    Write-Host "NEXUS was installed successfully!" -ForegroundColor Green
    Write-Host "Installation directory: $installDir"
    Write-Host "Version: $version"
    Write-Host ""
    Write-Host "Open a new terminal and run: nexus --help" -ForegroundColor Yellow
}
catch {
    Write-Progress -Activity "Installing NEXUS" -Completed
    Write-Host ""
    Write-Host "Installation failed: $_" -ForegroundColor Red
    exit 1
}
