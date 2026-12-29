; HyprlandCypher PATH helpers shared by the installer and the uninstaller.
;
; HKCU\Environment\Path is a ';'-separated list. These macros only ever remove or
; test the exact $INSTDIR folder (an optional trailing backslash is accepted) and
; leave every other entry untouched, in order.
;
; Registers used internally (callers must not rely on them across a macro call):
;   $R0 remaining string, $R1 match, $R2/$R3 lengths, $R4 offset/length, $R5 token
;
; Note: NSIS strings are limited to 1024 characters. Callers must skip PATH values
; at or above HYPR_PATH_MAX (1000) characters before reading, and the installer
; must also refuse to append when the new value would reach HYPR_PATH_MAX.
; Quoted entries ("C:\...") and unexpanded %VAR% forms are not matched.

!ifndef HYPRPATH_NSH
!define HYPRPATH_NSH

!define HYPR_PATH_MAX 1000

!include "LogicLib.nsh"
!include "StrFunc.nsh"
${StrStr}

; ---------------------------------------------------------------------------
; !insertmacro HyprPathHasEntry STR RESULT
;   RESULT = "1" if STR contains a token equal to $INSTDIR (or $INSTDIR\).
;   RESULT = "" otherwise.
; ---------------------------------------------------------------------------
!macro HyprPathHasEntry STR RESULT
  StrCpy ${RESULT} ""
  StrCpy $R0 "${STR};"
  ${DoWhile} $R0 != ""
    ${StrStr} $R1 $R0 ";"
    ${If} $R1 == ""
      ${ExitDo}
    ${EndIf}
    StrLen $R2 $R0             ; length of the remaining string (ends with ';')
    StrLen $R3 $R1             ; length from the first ';' to the end
    IntOp $R4 $R2 - $R3        ; characters before the first ';' = token length
    StrCpy $R5 $R0 $R4         ; token
    IntOp $R2 $R3 - 1          ; characters left after the ';'
    IntOp $R4 $R4 + 1          ; offset just after the token and its ';'
    StrCpy $R0 $R0 $R2 $R4     ; advance to the next token
    ${If} $R5 == "$INSTDIR"
    ${OrIf} $R5 == "$INSTDIR\"
      StrCpy ${RESULT} "1"
      ${ExitDo}
    ${EndIf}
  ${Loop}
!macroend

; ---------------------------------------------------------------------------
; !insertmacro HyprPathRemoveEntry STR RESULT
;   RESULT = STR without the $INSTDIR token. Empty tokens are dropped and the
;   remaining entries are joined with single ';' separators. RESULT = "" when
;   no entries are left.
; ---------------------------------------------------------------------------
!macro HyprPathRemoveEntry STR RESULT
  StrCpy ${RESULT} ""
  StrCpy $R0 "${STR};"
  ${DoWhile} $R0 != ""
    ${StrStr} $R1 $R0 ";"
    ${If} $R1 == ""
      ${ExitDo}
    ${EndIf}
    StrLen $R2 $R0
    StrLen $R3 $R1
    IntOp $R4 $R2 - $R3
    StrCpy $R5 $R0 $R4
    IntOp $R2 $R3 - 1
    IntOp $R4 $R4 + 1
    StrCpy $R0 $R0 $R2 $R4
    ${If} $R5 != ""
    ${AndIf} $R5 != "$INSTDIR"
    ${AndIf} $R5 != "$INSTDIR\"
      ${If} ${RESULT} == ""
        StrCpy ${RESULT} "$R5"
      ${Else}
        StrCpy ${RESULT} "${RESULT};$R5"
      ${EndIf}
    ${EndIf}
  ${Loop}
!macroend

!endif
