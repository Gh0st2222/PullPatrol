; "Delete the application data" also takes the reviews, the copies of repositories and the saved keys along.
!macro NSIS_HOOK_PREUNINSTALL
  ${If} $DeleteAppDataCheckboxState = 1
  ${AndIf} $UpdateMode <> 1
    !insertmacro CheckIfAppIsRunning "$INSTDIR\${MAINBINARYNAME}.exe" "${PRODUCTNAME}"
    ExecWait '"$INSTDIR\${MAINBINARYNAME}.exe" --forget'
  ${EndIf}
!macroend

; The installer itself runs on every 64-bit computer. It carries the app twice and leaves the one that suits the processor.
; 40 is PF_AVX2_INSTRUCTIONS_AVAILABLE. A Windows that doesn't know the number says no, and gets the version for all.
; /NOAVX2 on the command line takes the version for all in any case.
!macro NSIS_HOOK_POSTINSTALL
  ${If} ${FileExists} "$INSTDIR\PullPatrol-avx2.exe"
    Push $0
    Push $1
    Push $2
    System::Call "kernel32::IsProcessorFeaturePresent(i 40) i .r0"
    ClearErrors
    ${GetOptions} $CMDLINE "/NOAVX2" $1
    ${IfNot} ${Errors}
      StrCpy $0 0
    ${EndIf}
    ${If} $0 <> 0
      Delete "$INSTDIR\${MAINBINARYNAME}.exe.old"
      ClearErrors
      Rename "$INSTDIR\${MAINBINARYNAME}.exe" "$INSTDIR\${MAINBINARYNAME}.exe.old"
      ${IfNot} ${Errors}
        Rename "$INSTDIR\PullPatrol-avx2.exe" "$INSTDIR\${MAINBINARYNAME}.exe"
        ${If} ${Errors}
          Rename "$INSTDIR\${MAINBINARYNAME}.exe.old" "$INSTDIR\${MAINBINARYNAME}.exe"
        ${EndIf}
      ${EndIf}
      Delete "$INSTDIR\${MAINBINARYNAME}.exe.old"
    ${EndIf}
    Delete "$INSTDIR\PullPatrol-avx2.exe"
    ; Windows was told the size with both.
    ${GetSize} "$INSTDIR" "/S=0K /G=0" $0 $1 $2
    WriteRegDWORD SHCTX "${UNINSTKEY}" "EstimatedSize" "$0"
    Pop $2
    Pop $1
    Pop $0
    ClearErrors
  ${EndIf}
!macroend
