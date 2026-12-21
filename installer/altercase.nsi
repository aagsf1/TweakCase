; Instalador do AlterCase (NSIS). Instala só para o usuário atual: não exige administrador.
; Uso: makensis -DEXE=caminho\altercase.exe -DICONE=caminho\icon.ico -DVERSAO=0.4.5 -DSAIDA=caminho\Setup.exe altercase.nsi
Unicode true
SetCompressor /SOLID lzma

!ifndef VERSAO
  !define VERSAO "0.4.5"
!endif
!define NOME "AlterCase"

Name "${NOME}"
OutFile "${SAIDA}"
InstallDir "$LOCALAPPDATA\Programs\${NOME}"
InstallDirRegKey HKCU "Software\${NOME}" "Dir"
RequestExecutionLevel user

VIProductVersion "${VERSAO}.0"
VIAddVersionKey /LANG=1046 "ProductName" "${NOME}"
VIAddVersionKey /LANG=1046 "FileDescription" "Instalador do ${NOME}"
VIAddVersionKey /LANG=1046 "FileVersion" "${VERSAO}"
VIAddVersionKey /LANG=1046 "CompanyName" "Ary S. Filho"
VIAddVersionKey /LANG=1046 "LegalCopyright" "Copyright (c) 2026 Ary S. Filho. Licença MIT."

!include "MUI2.nsh"
!include "LogicLib.nsh"
!define MUI_ICON "${ICONE}"
!define MUI_UNICON "${ICONE}"
!define MUI_FINISHPAGE_RUN "$INSTDIR\altercase.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Abrir o AlterCase agora"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "PortugueseBR"

; Encerra o AlterCase se estiver aberto (senão o Windows não deixa sobrescrever ou apagar o .exe).
!macro EncerrarAlterCase
  nsExec::Exec 'taskkill /F /IM altercase.exe'
  Pop $R9
  Sleep 800
!macroend

Section "AlterCase" SecPrincipal
  !insertmacro EncerrarAlterCase
  ; O AlterCase usa o WebView2 (já vem no Windows 11 e na maioria dos Windows 10).
  ReadRegStr $0 HKLM "SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" "pv"
  ${If} $0 == ""
    ReadRegStr $0 HKCU "Software\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" "pv"
  ${EndIf}
  ${If} $0 == ""
    MessageBox MB_OK|MB_ICONINFORMATION "Não encontrei o Microsoft Edge WebView2 Runtime. Sem ele, a paleta e a janela de configurações não abrem (os atalhos diretos funcionam). Instale-o pela página de downloads do WebView2 da Microsoft."
  ${EndIf}

  SetOutPath "$INSTDIR"
  File "${EXE}"
  File "..\LICENSE"
  File "..\LICENCAS-TERCEIROS.txt"
  WriteUninstaller "$INSTDIR\Desinstalar.exe"
  CreateShortcut "$SMPROGRAMS\${NOME}.lnk" "$INSTDIR\altercase.exe"

  WriteRegStr HKCU "Software\${NOME}" "Dir" "$INSTDIR"
  !define CHAVE_DESINSTALAR "Software\Microsoft\Windows\CurrentVersion\Uninstall\${NOME}"
  WriteRegStr HKCU "${CHAVE_DESINSTALAR}" "DisplayName" "${NOME}"
  WriteRegStr HKCU "${CHAVE_DESINSTALAR}" "DisplayVersion" "${VERSAO}"
  WriteRegStr HKCU "${CHAVE_DESINSTALAR}" "DisplayIcon" "$INSTDIR\altercase.exe"
  WriteRegStr HKCU "${CHAVE_DESINSTALAR}" "Publisher" "Ary S. Filho"
  WriteRegStr HKCU "${CHAVE_DESINSTALAR}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${CHAVE_DESINSTALAR}" "UninstallString" '"$INSTDIR\Desinstalar.exe"'
  WriteRegDWORD HKCU "${CHAVE_DESINSTALAR}" "NoModify" 1
  WriteRegDWORD HKCU "${CHAVE_DESINSTALAR}" "NoRepair" 1
SectionEnd

Section "Uninstall"
  !insertmacro EncerrarAlterCase
  Delete "$INSTDIR\altercase.exe"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\LICENCAS-TERCEIROS.txt"
  Delete "$INSTDIR\Desinstalar.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\${NOME}.lnk"
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "${NOME}"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\${NOME}"
  DeleteRegKey HKCU "Software\${NOME}"
  ; A configuração (%APPDATA%\AlterCase) é mantida de propósito.
SectionEnd
