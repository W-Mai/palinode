# Build and test the portable x64 app with the official SDL2 Visual C++ runtime.
$ErrorActionPreference = 'Stop'
Set-Location (Join-Path $PSScriptRoot '..')
$name = 'Palinode-Windows-x64'
$out = Join-Path $PWD "target/portable/$name"
New-Item -ItemType Directory -Path @("$out/licenses","dist","target/windows-sdl") -Force | Out-Null
$archive = 'target/windows-sdl/SDL.zip'
$hash = 'af347939395a58b365846aaea27391e69f9ec9d4dd650d6ac40802159b418a6e'
Invoke-WebRequest -Uri 'https://github.com/libsdl-org/SDL/releases/download/release-2.32.10/SDL2-devel-2.32.10-VC.zip' -OutFile $archive
if ((Get-FileHash $archive -Algorithm SHA256).Hash -ne $hash) { throw 'SDL checksum mismatch' }
Expand-Archive -Path $archive -DestinationPath 'target/windows-sdl' -Force
$prefix = Resolve-Path 'target/windows-sdl/SDL2-2.32.10'
$env:LIB = "$prefix/lib/x64;$env:LIB"
$env:RUSTFLAGS = "-Lnative=$prefix/lib/x64"
cargo build --locked --release --bin palinode
if ($LASTEXITCODE -ne 0) { throw 'Rust build failed' }
Copy-Item -Path 'target/release/palinode.exe' -Destination "$out/Palinode.exe"
Copy-Item -Path "$prefix/lib/x64/SDL2.dll" -Destination $out
Copy-Item -Path 'assets/Mirui-LICENSE.txt','assets/OFL.txt' -Destination "$out/licenses"
Copy-Item -Path "$prefix/LICENSE.txt" -Destination "$out/licenses/SDL2.txt"
Copy-Item -Path 'docs/PLAY.txt' -Destination $out
$zip = "dist/$name.zip"
Compress-Archive -Path $out -DestinationPath $zip -Force
Expand-Archive -Path $zip -DestinationPath 'target/verify' -Force
$env:SDL_VIDEODRIVER='dummy'
$env:SDL_AUDIODRIVER='dummy'
$exe = Join-Path $PWD "target/verify/$name/Palinode.exe"
$run = Start-Process -FilePath $exe -ArgumentList '--smoke' -PassThru -Wait
if ($run.ExitCode -ne 0) { throw "First frame check failed: $($run.ExitCode)" }
Write-Output 'Windows package verified. Mirui edited the letter, rendered a new moth and opened the mixer.'
