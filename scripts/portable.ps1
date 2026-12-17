# Packs portable Recam build after `pnpm tauri build`
$ErrorActionPreference = 'Stop'
$root = Join-Path $PSScriptRoot '..' | Resolve-Path
$tauri = "$root\src-tauri"
$version = (Get-Content "$tauri\tauri.conf.json" -Raw | ConvertFrom-Json).version
$out = "$tauri\target\release\bundle\portable"
$stage = "$out\Recam"

Remove-Item $out -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force "$stage\resources\x86", "$stage\licenses" | Out-Null

$exeSrc = $null
foreach($cand in @("$tauri\target\release\recam.exe","$tauri\target\release\Recam.exe")){
  if(Test-Path $cand){ $exeSrc = $cand; break }
}
if(-not $exeSrc){ throw "missing exe: recam.exe not found in target/release" }
Copy-Item $exeSrc "$stage\Recam.exe"

$res = "$tauri\resources"
foreach ($f in 'adb.exe','AdbWinApi.dll','AdbWinUsbApi.dll','recam_cam.dll','scrcpy-server','scrcpy-server.sha256') {
    if(Test-Path "$res\$f"){ Copy-Item "$res\$f" "$stage\resources\" -Force }
}
Copy-Item "$res\x86\recam_cam.dll" "$stage\resources\x86\" -Force -ErrorAction SilentlyContinue

Copy-Item "$res\licenses\*" "$stage\licenses\" -Force
Copy-Item "$root\LICENSE" "$stage\LICENSE.txt" -Force
Copy-Item "$root\THIRD_PARTY_NOTICES.md" "$stage\THIRD_PARTY_NOTICES.md" -Force
@"
This is the portable Recam: nothing is installed, and settings are kept in the "data" folder
next to Recam.exe. On the first start Recam asks once for administrator rights to add
"Recam Camera" to Windows. Before deleting this folder, open Settings and choose
"Remove Recam Camera from Windows".

Delete this file to make Recam keep its settings in %APPDATA%\Recam like the installed version.
"@ | Out-File -Encoding utf8 "$stage\portable.txt"

$zip = "$out\Recam_${version}_x64-portable.zip"
Add-Type -AssemblyName System.IO.Compression.FileSystem
$level = if ([Enum]::IsDefined([IO.Compression.CompressionLevel], 'SmallestSize')) { [IO.Compression.CompressionLevel]::SmallestSize } else { [IO.Compression.CompressionLevel]::Optimal }
[IO.Compression.ZipFile]::CreateFromDirectory($stage, $zip, $level, $false)
Remove-Item $stage -Recurse -Force

if ($env:TAURI_SIGNING_PRIVATE_KEY -or $env:TAURI_SIGNING_PRIVATE_KEY_PATH) {
    Push-Location $root
    try { pnpm tauri signer sign --app-version $version $zip | Out-Host } finally { Pop-Location }
}
Write-Host "portable: $zip ($([math]::Round((Get-Item $zip).Length / 1MB, 1)) MB)"
