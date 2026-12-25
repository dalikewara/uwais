#!/usr/bin/env bash

set -euo pipefail

PROJECT_NAME="uwais"
TARGET="x86_64-pc-windows-msvc"
VERSION="$(grep '^version' Cargo.toml | head -n1 | cut -d '"' -f2)"

if [ "${SIGNPATH_ENABLED:-false}" = "true" ]; then
    WIN_SUFFIX="windows"
else
    WIN_SUFFIX="unsigned-windows"
fi

BASE_NAME="${PROJECT_NAME}-v${VERSION}-x86_64-${WIN_SUFFIX}"
INSTALLER_NAME="${BASE_NAME}-installer"

ps_cmd() {
    if command -v pwsh >/dev/null 2>&1; then
        pwsh -NoProfile -Command "$1"
    else
        powershell.exe -NoProfile -Command "$1"
    fi
}

cmd_env() {
    echo "UWAIS_VERSION=${VERSION}"
    echo "UWAIS_WIN_SUFFIX=${WIN_SUFFIX}"
}

cmd_build() {
    echo "Building ${PROJECT_NAME} v${VERSION} (${TARGET})..."
    cargo build --release --target "${TARGET}"

    mkdir -p stage dist
    cp "target/${TARGET}/release/${PROJECT_NAME}.exe" "stage/${PROJECT_NAME}.exe"
}

cmd_apply_signed() {
    local src_dir="${1:?missing source directory}"
    local dest_file="${2:?missing destination file}"
    local extract_dir="${src_dir}-extracted"

    ps_cmd "
        \$signedExe = Get-ChildItem -Path '${src_dir}' -Recurse -Filter '*.exe' | Select-Object -First 1
        if (-not \$signedExe) {
            \$signedZip = Get-ChildItem -Path '${src_dir}' -Recurse -Filter '*.zip' | Select-Object -First 1
            if (\$signedZip) {
                Expand-Archive -Path \$signedZip.FullName -DestinationPath '${extract_dir}' -Force
                \$signedExe = Get-ChildItem -Path '${extract_dir}' -Recurse -Filter '*.exe' | Select-Object -First 1
            }
        }
        if (-not \$signedExe) {
            Write-Error 'Signed executable not found in ${src_dir}'
            exit 1
        }
        Copy-Item \$signedExe.FullName '${dest_file}' -Force
    "
}

cmd_package() {
    mkdir -p dist
    cp "stage/${PROJECT_NAME}.exe" "dist/${BASE_NAME}.exe"
    ps_cmd "Compress-Archive -Path 'stage/${PROJECT_NAME}.exe' -DestinationPath 'dist/${BASE_NAME}.zip' -Force"

    echo "Packaged:"
    echo "  dist/${BASE_NAME}.exe"
    echo "  dist/${BASE_NAME}.zip"
}

cmd_installer() {
    cat << 'EOF' > installer.iss
[Setup]
AppName=uwais
AppVersion={#MyAppVersion}
AppPublisher=Dali Kewara
AppPublisherURL=https://github.com/dalikewara/uwais
PrivilegesRequired=lowest
DefaultDirName={localappdata}\uwais
DefaultGroupName=uwais
OutputBaseFilename=uwais-v{#MyAppVersion}-x86_64-{#MyWinSuffix}-installer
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

    local iscc="${ISCC_PATH:-/c/Program Files (x86)/Inno Setup 6/iscc.exe}"
    MSYS_NO_PATHCONV=1 "${iscc}" \
        "/DMyAppVersion=${VERSION}" \
        "/DMyWinSuffix=${WIN_SUFFIX}" \
        "/Odist" \
        installer.iss

    echo "Created installer:"
    echo "  dist/${INSTALLER_NAME}.exe"
}

cmd_checksums() {
    (
        cd dist
        sha256sum \
            "${BASE_NAME}.exe" \
            "${BASE_NAME}.zip" \
            "${INSTALLER_NAME}.exe" \
            > SHA256SUMS-windows.txt
    )

    echo "Generated checksums:"
    echo "  dist/SHA256SUMS-windows.txt"
}

cmd_cleanup_unsigned() {
    local tag="${GITHUB_REF_NAME:?GITHUB_REF_NAME is required}"

    for asset in \
        "${PROJECT_NAME}-v${VERSION}-x86_64-unsigned-windows.exe" \
        "${PROJECT_NAME}-v${VERSION}-x86_64-unsigned-windows.zip" \
        "${PROJECT_NAME}-v${VERSION}-x86_64-unsigned-windows-installer.exe"; do
        gh release delete-asset "${tag}" "${asset}" --yes 2>/dev/null || true
    done
}

case "${1:-all}" in
    env)
        cmd_env
        ;;
    build)
        cmd_build
        ;;
    apply-signed)
        cmd_apply_signed "${2:-}" "${3:-}"
        ;;
    package)
        cmd_package
        ;;
    installer)
        cmd_installer
        ;;
    cleanup-unsigned)
        cmd_cleanup_unsigned
        ;;
    checksums)
        cmd_checksums
        ;;
    all)
        cmd_build
        cmd_package
        cmd_installer
        cmd_checksums
        ;;
    *)
        echo "Usage: $0 [all|env|build|apply-signed <src_dir> <dest_file>|package|installer|cleanup-unsigned|checksums]" >&2
        exit 1
        ;;
esac
