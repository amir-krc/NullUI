# Install the latest verified NullUI CLI release on Windows.
$ErrorActionPreference = 'Stop'
$repo = 'https://github.com/kakaxvpn-ctrl/NullUI'

if ($env:NULLUI_VERSION) {
    $version = $env:NULLUI_VERSION
} else {
    try {
        $version = (Invoke-RestMethod -Uri 'https://api.github.com/repos/kakaxvpn-ctrl/NullUI/releases/latest').tag_name
    } catch {
        throw 'NullUI installer: could not find the latest release.'
    }
}
if ($version -notmatch '^v[0-9]+\.[0-9]+\.[0-9]+(?:-[0-9A-Za-z.-]+)?$') {
    throw "NullUI installer: invalid release version: $version"
}

switch ([System.Runtime.InteropServices.RuntimeInformation]::OSArchitecture.ToString()) {
    'X64' { $target = 'x86_64-pc-windows-msvc' }
    default { throw 'NullUI installer: this Windows architecture has no CLI release yet.' }
}

$asset = "nullui-cli-$version-$target.zip"
$url = "$repo/releases/download/$version/$asset"
$temporary = Join-Path ([System.IO.Path]::GetTempPath()) ([System.IO.Path]::GetRandomFileName())
New-Item -ItemType Directory -Path $temporary | Out-Null
try {
    $archive = Join-Path $temporary $asset
    $checksum = Join-Path $temporary "$asset.sha256"
    try {
        Invoke-WebRequest -Uri $url -OutFile $archive
        Invoke-WebRequest -Uri "$url.sha256" -OutFile $checksum
    } catch {
        throw "NullUI installer: CLI release assets are unavailable for $version on $target. See $repo/releases"
    }
    $expected = ((Get-Content $checksum -Raw).Trim() -split '\s+')[0].ToLowerInvariant()
    if ($expected -notmatch '^[0-9a-f]{64}$') {
        throw 'NullUI installer: invalid SHA-256 file.'
    }
    $actual = (Get-FileHash -Path $archive -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($actual -ne $expected) {
        throw 'NullUI installer: checksum mismatch; installation stopped.'
    }
    Expand-Archive -Path $archive -DestinationPath $temporary
    $destination = if ($env:NULLUI_INSTALL_DIR) { $env:NULLUI_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA 'NullUI\bin' }
    New-Item -ItemType Directory -Force -Path $destination | Out-Null
    Copy-Item (Join-Path $temporary 'nullui.exe') (Join-Path $destination 'nullui.exe') -Force
    $userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
    if (($userPath -split ';') -notcontains $destination) {
        [Environment]::SetEnvironmentVariable('Path', "$userPath;$destination", 'User')
    }
    $env:Path = "$destination;$env:Path"
    Write-Host "Installed NullUI CLI $version at $destination\nullui.exe"
    Write-Host 'Open a new terminal to use nullui from any directory.'
} finally {
    Remove-Item -Recurse -Force $temporary -ErrorAction SilentlyContinue
}
