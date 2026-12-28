Unicode true
ManifestDPIAware true
SetCompressor /SOLID lzma

!include "MUI2.nsh"
!include "FileFunc.nsh"
!include "x64.nsh"

!ifndef BUNDLE_DIR
  !error "BUNDLE_DIR must point to the Kurogane directory bundle"
!endif
!ifndef OUT_FILE
  !define OUT_FILE "..\dist\YandexRust-Privacy-Chromium-Setup-x64.exe"
!endif
!ifndef APP_VERSION
  !define APP_VERSION "0.1.1"
!endif

!define PRODUCT_NAME "YandexRust Privacy Chromium"
!define APP_EXE "yandexrust-chromium-probe.exe"
!define PUBLISHER "YandexRust Privacy"
!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCT_NAME}"

Name "${PRODUCT_NAME}"
Caption "${PRODUCT_NAME} — мастер установки"
BrandingText "YandexRust Privacy"
OutFile "${OUT_FILE}"
InstallDir "$LOCALAPPDATA\Programs\YandexRust Privacy Chromium"
InstallDirRegKey HKCU "Software\${PRODUCT_NAME}" "InstallDir"
RequestExecutionLevel user
ShowInstDetails nevershow
ShowUninstDetails nevershow

VIProductVersion "${APP_VERSION}.0"
VIAddVersionKey "ProductName" "${PRODUCT_NAME}"
VIAddVersionKey "FileDescription" "Chromium-браузер на Rust"
VIAddVersionKey "CompanyName" "${PUBLISHER}"
VIAddVersionKey "FileVersion" "${APP_VERSION}"
VIAddVersionKey "ProductVersion" "${APP_VERSION}"
VIAddVersionKey "LegalCopyright" "YandexRust Privacy"

!define MUI_ABORTWARNING
!define MUI_WELCOMEPAGE_TITLE "Установка YandexRust Privacy Chromium"
!define MUI_WELCOMEPAGE_TEXT "Мастер установит экспериментальную версию браузера на движке Chromium. Для продолжения нажмите «Далее».$\r$\n$\r$\nЭто отдельная тестовая сборка и она не заменяет основную версию браузера."
!define MUI_LICENSEPAGE_TEXT_TOP "Перед продолжением ознакомьтесь с лицензией."
!define MUI_DIRECTORYPAGE_TEXT_TOP "Выберите папку, в которую будет установлен браузер."
!define MUI_FINISHPAGE_TITLE "Установка завершена"
!define MUI_FINISHPAGE_TEXT "YandexRust Privacy Chromium установлен.$\r$\nНажмите «Готово», чтобы закрыть мастер."
!define MUI_FINISHPAGE_RUN "$INSTDIR\${APP_EXE}"
!define MUI_FINISHPAGE_RUN_TEXT "Запустить браузер"
!define MUI_STARTMENUPAGE_DEFAULTFOLDER "${PRODUCT_NAME}"
!define MUI_STARTMENUPAGE_REGISTRY_ROOT "HKCU"
!define MUI_STARTMENUPAGE_REGISTRY_KEY "Software\${PRODUCT_NAME}"
!define MUI_STARTMENUPAGE_REGISTRY_VALUENAME "Start Menu Folder"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "..\..\LICENSE"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_STARTMENU Application $StartMenuFolder
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "Russian"

Var StartMenuFolder

Function .onInit
  SetShellVarContext current
  ${IfNot} ${RunningX64}
    MessageBox MB_ICONSTOP|MB_OK "Эта сборка предназначена для 64-разрядной Windows."
    Abort
  ${EndIf}
FunctionEnd

Function un.onInit
  SetShellVarContext current
FunctionEnd

Section "Установка" SEC_INSTALL
  SetShellVarContext current
  SetOutPath "$INSTDIR"
  File /r "${BUNDLE_DIR}\*"

  WriteRegStr HKCU "Software\${PRODUCT_NAME}" "InstallDir" "$INSTDIR"
  WriteUninstaller "$INSTDIR\uninstall.exe"

  !insertmacro MUI_STARTMENU_WRITE_BEGIN Application
    CreateDirectory "$SMPROGRAMS\$StartMenuFolder"
    CreateShortcut "$SMPROGRAMS\$StartMenuFolder\YandexRust Privacy Chromium.lnk" "$INSTDIR\${APP_EXE}"
    CreateShortcut "$SMPROGRAMS\$StartMenuFolder\Удалить YandexRust Privacy Chromium.lnk" "$INSTDIR\uninstall.exe"
  !insertmacro MUI_STARTMENU_WRITE_END

  CreateShortcut "$DESKTOP\YandexRust Privacy Chromium.lnk" "$INSTDIR\${APP_EXE}"

  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "${PRODUCT_NAME}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${APP_VERSION}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "Publisher" "${PUBLISHER}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\${APP_EXE}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1
SectionEnd

Section "Uninstall"
  SetShellVarContext current
  !insertmacro MUI_STARTMENU_GETFOLDER Application $StartMenuFolder
  Delete "$SMPROGRAMS\$StartMenuFolder\YandexRust Privacy Chromium.lnk"
  Delete "$SMPROGRAMS\$StartMenuFolder\Удалить YandexRust Privacy Chromium.lnk"
  RMDir "$SMPROGRAMS\$StartMenuFolder"
  Delete "$DESKTOP\YandexRust Privacy Chromium.lnk"

  DeleteRegKey HKCU "${UNINSTALL_KEY}"
  DeleteRegKey HKCU "Software\${PRODUCT_NAME}"

  ; The browser profile is stored separately under %LOCALAPPDATA%\kurogane\profiles.
  ; It is intentionally preserved when the program is uninstalled.
  SetOutPath "$TEMP"
  RMDir /r "$INSTDIR"
SectionEnd
