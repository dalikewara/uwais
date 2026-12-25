#!/usr/bin/env bash

set -euo pipefail

PROJECT_NAME="uwais"
TARGET="x86_64-pc-windows-msvc"
VERSION="$(grep '^version' Cargo.toml | head -n1 | cut -d '"' -f2)"
BASE_NAME="${PROJECT_NAME}-v${VERSION}-x86_64-unsigned-windows"
INSTALLER_NAME="${BASE_NAME}-installer"

ps_cmd() {
    if command -v pwsh >/dev/null 2>&1; then
        pwsh -NoProfile -Command "$1"
    else
        powershell.exe -NoProfile -Command "$1"
    fi
}

echo "Building ${PROJECT_NAME} v${VERSION} (${TARGET})..."
cargo build --release --target "${TARGET}"

rm -rf stage dist
mkdir -p stage dist
cp "target/${TARGET}/release/${PROJECT_NAME}.exe" "stage/${PROJECT_NAME}.exe"

cp "stage/${PROJECT_NAME}.exe" "dist/${BASE_NAME}.exe"
ps_cmd "Compress-Archive -Path 'stage/${PROJECT_NAME}.exe' -DestinationPath 'dist/${BASE_NAME}.zip' -Force"

cat << 'EOF' > installer.iss
[Setup]
AppId=com.dalikewara.uwais
AppName=uwais
AppVersion={#MyAppVersion}
AppPublisher=Dali Kewara
AppPublisherURL=https://github.com/dalikewara/uwais
AppSupportURL=https://github.com/dalikewara/uwais/issues
AppUpdatesURL=https://github.com/dalikewara/uwais/releases
VersionInfoVersion={#MyAppVersion}
VersionInfoProductName=Uwais
VersionInfoDescription=Uwais Project Structure Generator Installer
VersionInfoCompany=Dali Kewara
VersionInfoCopyright=Copyright (c) 2024 Dali Kewara
PrivilegesRequired=lowest
DefaultDirName={localappdata}\uwais
DefaultGroupName=uwais
OutputBaseFilename=uwais-v{#MyAppVersion}-x86_64-unsigned-windows-installer
Compression=lzma
SolidCompression=yes
ChangesEnvironment=yes

[Files]
Source: "stage\uwais.exe"; DestDir: "{app}"; DestName: "uwais.exe"; Flags: ignoreversion

[Registry]
Root: HKCU; Subkey: "Environment"; ValueType: expandsz; ValueName: "Path"; ValueData: "{olddata};{app}"; Flags: preservestringtype; Check: NeedsAddPath(ExpandConstant('{app}'))

[UninstallDelete]
Type: dirifempty; Name: "{app}"

[Code]
const
  EnvironmentKey = 'Environment';

function NeedsAddPath(Param: string): boolean;
var
  OrigPath: string;
begin
  if not RegQueryStringValue(HKEY_CURRENT_USER, EnvironmentKey, 'Path', OrigPath) then
  begin
    Result := True;
    exit;
  end;
  Result := Pos(';' + Uppercase(Param) + ';', ';' + Uppercase(OrigPath) + ';') = 0;
end;

procedure RemovePath(Path: string);
var
  Paths: string;
  P: Integer;
begin
  if not RegQueryStringValue(HKEY_CURRENT_USER, EnvironmentKey, 'Path', Paths) then
    exit;

  P := Pos(';' + Uppercase(Path) + ';', ';' + Uppercase(Paths) + ';');
  if P = 0 then
    exit;

  if P > 1 then
    P := P - 1;

  Delete(Paths, P, Length(Path) + 1);
  RegWriteExpandStringValue(HKEY_CURRENT_USER, EnvironmentKey, 'Path', Paths);
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usUninstall then
    RemovePath(ExpandConstant('{app}'));
end;
EOF

ISCC="${ISCC_PATH:-/c/Program Files (x86)/Inno Setup 6/iscc.exe}"
MSYS_NO_PATHCONV=1 "${ISCC}" \
    "/DMyAppVersion=${VERSION}" \
    "/Odist" \
    installer.iss

rm -f installer.iss

(
    cd dist
    sha256sum \
        "${BASE_NAME}.exe" \
        "${BASE_NAME}.zip" \
        "${INSTALLER_NAME}.exe" \
        > SHA256SUMS-windows.txt
)

echo "Packaged:"
echo "  dist/${BASE_NAME}.exe"
echo "  dist/${BASE_NAME}.zip"
echo "  dist/${INSTALLER_NAME}.exe"
echo "  dist/SHA256SUMS-windows.txt"
