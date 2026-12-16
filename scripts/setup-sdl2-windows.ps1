# Downloads the official SDL2 development libraries for Windows (MSVC, x64).
#
# - sdl2/lib: import libraries (.lib), found by the linker through build.rs
# - SDL2.dll: copied next to Cargo.toml, where `cargo run` finds them
# - sdl2/licenses: SDL licenses, to ship with the binaries
#
# Nothing is committed: the folder and the DLLs are ignored by git.
# Usage (PowerShell, from anywhere): ./scripts/setup-sdl2-windows.ps1

$ErrorActionPreference = "Stop"

$SdlVersion = "2.32.10"
$SdlSha256 = "af347939395a58b365846aaea27391e69f9ec9d4dd650d6ac40802159b418a6e"

$ProjectDir = Split-Path -Parent $PSScriptRoot
$SdlDir = Join-Path $ProjectDir "sdl2"
$LibDir = Join-Path $SdlDir "lib"
$LicenseDir = Join-Path $SdlDir "licenses"
New-Item -ItemType Directory -Force $LibDir, $LicenseDir | Out-Null

# Download an archive, check its SHA-256 and extract it into sdl2/
function Get-SdlArchive([string]$Name, [string]$Url, [string]$Sha256) {
    $zip = Join-Path $SdlDir "$Name.zip"
    Write-Host "Downloading $Url"
    Invoke-WebRequest -Uri $Url -OutFile $zip
    $hash = (Get-FileHash -Algorithm SHA256 $zip).Hash.ToLower()
    if ($hash -ne $Sha256) {
        throw "$Name.zip: unexpected SHA-256 $hash"
    }
    Expand-Archive -Force $zip $SdlDir
    Remove-Item $zip
}

# SDL2
Get-SdlArchive "SDL2" "https://github.com/libsdl-org/SDL/releases/download/release-$SdlVersion/SDL2-devel-$SdlVersion-VC.zip" $SdlSha256
$sdl = Join-Path $SdlDir "SDL2-$SdlVersion"
Copy-Item "$sdl/lib/x64/SDL2.lib" $LibDir
Copy-Item "$sdl/lib/x64/SDL2.dll" $ProjectDir
Copy-Item "$sdl/LICENSE.txt" (Join-Path $LicenseDir "LICENSE.SDL2.txt")

Write-Host "SDL2 ready: you can run 'cargo build' / 'cargo run'"
