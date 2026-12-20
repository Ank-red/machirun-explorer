; Machirun Explorer NSIS インストーラーの追加設定（Tauri の installerHooks から読み込まれる）
!macro NSIS_HOOK_PREFINISHPAGE
  !define MUI_FINISHPAGE_SHOWREADME_NOTCHECKED
!macroend
