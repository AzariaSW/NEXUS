
$ErrorActionPreference = "Stop"

$root = Split-Path -Parent $MyInvocation.MyCommand.Path
$programDir = Join-Path $root "programs"
$expectedDir = Join-Path $root "expected"
$projectRoot = Split-Path -Parent $root

Push-Location $projectRoot
try {
    Write-Host "Building NEXUS..." -ForegroundColor Cyan

    cargo build

    if ($LASTEXITCODE -ne 0) {
        throw "Cargo build failed."
    }

    $compiler = Join-Path $projectRoot "target\debug\nexus.exe"

    if (-not (Test-Path $compiler)) {
        throw "Could not find target\debug\nexus.exe."
    }

    $files = Get-ChildItem -Path $programDir -Filter "*.nxs" |
        Sort-Object Name

    $passed = 0
    $failed = 0

    foreach ($file in $files) {
        Write-Host ""
        Write-Host "Testing $($file.Name)..." -ForegroundColor Cyan

        $expectedPath = Join-Path $expectedDir ($file.BaseName + ".txt")

        if (-not (Test-Path $expectedPath)) {
            Write-Host "FAIL - Expected-output file missing" -ForegroundColor Red
            $failed++
            continue
        }

        # Run the compiler and capture its complete output.
        $actualLines = & $compiler $file.FullName 2>&1
        $exitCode = $LASTEXITCODE

        if ($exitCode -ne 0) {
            Write-Host "FAIL - Compiler exited with code $exitCode" -ForegroundColor Red
            $failed++
            continue
        }

        # Convert captured output into one string.
        $output = ($actualLines | ForEach-Object { "$_" }) -join "`n"

        # Extract the actual VM program output.
        $outputParts = $output -split `
            "========== PROGRAM OUTPUT ==========", 2

        if ($outputParts.Count -lt 2) {
            Write-Host "FAIL - Program output section missing" -ForegroundColor Red
            $failed++
            continue
        }

        $vmParts = $outputParts[1] -split `
            "VM execution completed successfully!", 2

        if ($vmParts.Count -lt 2) {
            Write-Host "FAIL - VM execution did not complete" -ForegroundColor Red
            $failed++
            continue
        }

        $actual = $vmParts[0].Trim()
        $expected = (Get-Content -Raw -Path $expectedPath).Trim()

        # Compare actual and expected program output.
        if ($actual -eq $expected) {
            Write-Host "PASS $($file.BaseName)" -ForegroundColor Green
            $passed++
        }
        else {
            Write-Host "FAIL $($file.BaseName) - Output mismatch" -ForegroundColor Red

            Write-Host "`nExpected:"
            Write-Host $expected

            Write-Host "`nActual:"
            Write-Host $actual

            $failed++
        }
    }

    Write-Host ""
    Write-Host "========================================"
    Write-Host "NEXUS TEST RESULTS"
    Write-Host "========================================"
    Write-Host "Passed: $passed" -ForegroundColor Green
    Write-Host "Failed: $failed" -ForegroundColor Red
    Write-Host "Total:  $($files.Count)"

    if ($failed -gt 0) {
        exit 1
    }
}
finally {
    Pop-Location
}
