Unicode true
Name "Klavune"
OutFile "..\dist\Klavune-Setup.exe"
RequestExecutionLevel user
InstallDir "$LOCALAPPDATA\Programs\Klavune"
Icon "..\apps\desktop\assets\keytone.ico"
UninstallIcon "..\apps\desktop\assets\keytone.ico"
VIProductVersion "0.4.0.0"
VIAddVersionKey "FileVersion" "0.4.0"
VIAddVersionKey "FileDescription" "Klavune for Windows x64"
VIAddVersionKey "LegalCopyright" "Dharmananda Joshi"
VIAddVersionKey "CompanyName" "Dharmananda Joshi"
SetCompressor /SOLID zlib
LicenseData "..\docs\EULA.txt"
Page license
Page instfiles
UninstPage uninstConfirm
UninstPage instfiles
Section
 SetShellVarContext current
 FindWindow $0 "KlavuneWindow" "KlavuneBackground"
 IntCmp $0 0 +3
 SendMessage $0 32772 0 0 /TIMEOUT=2000
 Sleep 700
 SetOutPath "$INSTDIR"
 File "..\dist\Klavune.exe"
 File "..\THIRD_PARTY_NOTICES.md"
 File "..\docs\EULA.txt"
 File "..\docs\PRIVACY.md"
 File "..\docs\TERMS.txt"
 WriteUninstaller "$INSTDIR\Uninstall.exe"
 CreateShortcut "$SMPROGRAMS\Klavune.lnk" "$INSTDIR\Klavune.exe"
 WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Klavune" "DisplayName" "Klavune"
 WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Klavune" "Publisher" "Dharmananda Joshi"
 WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Klavune" "DisplayVersion" "0.4.0"
 WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Klavune" "DisplayIcon" "$INSTDIR\Klavune.exe"
 WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Klavune" "UninstallString" '"$INSTDIR\Uninstall.exe"'
 IfSilent +3
 MessageBox MB_YESNO "Open Klavune? You can enable Start at login in settings." IDNO +2
 Exec '"$INSTDIR\Klavune.exe"'
SectionEnd
Section "Uninstall"
 SetShellVarContext current
 ExecWait '"$INSTDIR\Klavune.exe" --quit'
 Sleep 700
 DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Klavune"
 DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Klavune"
 Delete "$SMPROGRAMS\Klavune.lnk"
 Delete "$INSTDIR\Klavune.exe"
 Delete "$INSTDIR\THIRD_PARTY_NOTICES.md"
 Delete "$INSTDIR\EULA.txt"
 Delete "$INSTDIR\PRIVACY.md"
 Delete "$INSTDIR\TERMS.txt"
 Delete "$INSTDIR\Uninstall.exe"
 RMDir "$INSTDIR"
SectionEnd
