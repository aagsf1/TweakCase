; Instalador do TweakCase (NSIS). Instala só para o usuário atual: não exige administrador.
; Uso: makensis -DEXE=caminho\tweakcase.exe -DICONE=caminho\icon.ico -DVERSAO=0.6.2 -DSAIDA=caminho\Setup.exe tweakcase.nsi
Unicode true
SetCompressor /SOLID lzma

!ifndef VERSAO
  !define VERSAO "0.6.2"
!endif
!define NOME "TweakCase"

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
!define MUI_FINISHPAGE_RUN "$INSTDIR\tweakcase.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Abrir o TweakCase agora"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "PortugueseBR"

; Encerra o TweakCase se estiver aberto (senão o Windows não deixa sobrescrever ou apagar o .exe).
!macro EncerrarTweakCase
  nsExec::Exec 'taskkill /F /IM tweakcase.exe'
  Pop $R9
  Sleep 800
!macroend

; O programa se chamava AlterCase até a versão 0.4.7. Remove a instalação antiga (arquivos, atalho,
; registro) e, se ela iniciava com o sistema, liga o mesmo para o TweakCase. A configuração em
; %APPDATA%\AlterCase é mantida: o programa a copia na primeira execução.
!macro RemoverAlterCase
  nsExec::Exec 'taskkill /F /IM altercase.exe'
  Pop $R9
  Sleep 400
  ReadRegStr $R0 HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "AlterCase"
  ReadRegStr $R1 HKCU "Software\AlterCase" "Dir"
  ${If} $R1 == ""
    StrCpy $R1 "$LOCALAPPDATA\Programs\AlterCase"
  ${EndIf}
  Delete "$R1\altercase.exe"
  Delete "$R1\LICENSE"
  Delete "$R1\LICENCAS-TERCEIROS.txt"
  Delete "$R1\Desinstalar.exe"
  RMDir "$R1"
  Delete "$SMPROGRAMS\AlterCase.lnk"
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "AlterCase"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\AlterCase"
  DeleteRegKey HKCU "Software\AlterCase"
  RMDir /r "$LOCALAPPDATA\AlterCase"
!macroend

Section "TweakCase" SecPrincipal
  !insertmacro EncerrarTweakCase
  !insertmacro RemoverAlterCase
  ; O TweakCase usa o WebView2 (já vem no Windows 11 e na maioria dos Windows 10).
  ; /SD IDOK: na instalação silenciosa (/S, usada pelo Winget) o aviso não aparece, para não travar à espera de clique.
  ReadRegStr $0 HKLM "SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" "pv"
  ${If} $0 == ""
    ReadRegStr $0 HKCU "Software\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" "pv"
  ${EndIf}
  ${If} $0 == ""
    MessageBox MB_OK|MB_ICONINFORMATION "Não encontrei o Microsoft Edge WebView2 Runtime. Sem ele, a paleta e a janela de configurações não abrem (os atalhos diretos funcionam). Instale-o pela página de downloads do WebView2 da Microsoft." /SD IDOK
  ${EndIf}

  SetOutPath "$INSTDIR"
  File "${EXE}"
  File "..\LICENSE"
  File "..\LICENCAS-TERCEIROS.txt"
  WriteUninstaller "$INSTDIR\Desinstalar.exe"
  CreateShortcut "$SMPROGRAMS\${NOME}.lnk" "$INSTDIR\tweakcase.exe"

  WriteRegStr HKCU "Software\${NOME}" "Dir" "$INSTDIR"
  !define CHAVE_DESINSTALAR "Software\Microsoft\Windows\CurrentVersion\Uninstall\${NOME}"
  WriteRegStr HKCU "${CHAVE_DESINSTALAR}" "DisplayName" "${NOME}"
  WriteRegStr HKCU "${CHAVE_DESINSTALAR}" "DisplayVersion" "${VERSAO}"
  WriteRegStr HKCU "${CHAVE_DESINSTALAR}" "DisplayIcon" "$INSTDIR\tweakcase.exe"
  WriteRegStr HKCU "${CHAVE_DESINSTALAR}" "Publisher" "Ary S. Filho"
  WriteRegStr HKCU "${CHAVE_DESINSTALAR}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${CHAVE_DESINSTALAR}" "UninstallString" '"$INSTDIR\Desinstalar.exe"'
  WriteRegDWORD HKCU "${CHAVE_DESINSTALAR}" "NoModify" 1
  WriteRegDWORD HKCU "${CHAVE_DESINSTALAR}" "NoRepair" 1
  ${If} $R0 != ""
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "${NOME}" '"$INSTDIR\tweakcase.exe"'
  ${EndIf}
SectionEnd

Section "Uninstall"
  !insertmacro EncerrarTweakCase
  Delete "$INSTDIR\tweakcase.exe"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\LICENCAS-TERCEIROS.txt"
  Delete "$INSTDIR\Desinstalar.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\${NOME}.lnk"
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "${NOME}"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\${NOME}"
  DeleteRegKey HKCU "Software\${NOME}"
  ; A configuração (%APPDATA%\TweakCase) é mantida de propósito.
SectionEnd
