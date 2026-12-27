$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot
$sourceRoot = Join-Path $repoRoot "vendor/EZcall"

if (-not (Get-Command git -ErrorAction SilentlyContinue)) {
    throw "Git is required. Install Git for Windows and retry."
}
if (-not (Get-Command java -ErrorAction SilentlyContinue)) {
    throw "JDK 21 is required. Install a JDK 21 distribution and configure JAVA_HOME."
}

Push-Location $repoRoot
try {
    git submodule update --init --recursive
    if ($LASTEXITCODE -ne 0) { throw "Could not initialize the pinned EZcall source submodule." }

    $gradle = Join-Path $sourceRoot "android/gradlew.bat"
    if (-not (Test-Path $gradle)) { throw "Gradle wrapper not found at $gradle" }

    Push-Location (Join-Path $sourceRoot "android")
    try {
        & $gradle :app:assembleDebug :receiver:assembleDebug :app:testDebugUnitTest :receiver:testDebugUnitTest
        if ($LASTEXITCODE -ne 0) { throw "Android build or unit tests failed." }
    }
    finally {
        Pop-Location
    }

    Write-Host ""
    Write-Host "Debug APK outputs:"
    Write-Host (Join-Path $sourceRoot "android/app/build/outputs/apk/debug/app-debug.apk")
    Write-Host (Join-Path $sourceRoot "android/receiver/build/outputs/apk/debug/receiver-debug.apk")
    Write-Host "Note: these are upstream EZcall debug builds, not yet rebranded Matin Phone release builds."
}
finally {
    Pop-Location
}
