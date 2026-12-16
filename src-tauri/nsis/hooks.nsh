!macro NSIS_HOOK_PREINSTALL
  nsExec::ExecToLog 'taskkill /F /IM stellar-workbench.exe'
  Sleep 300
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  nsExec::ExecToLog 'taskkill /F /IM stellar-workbench.exe'
  Sleep 300
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "StellarWorkbench"
  nsExec::ExecToLog 'powershell -NoProfile -NonInteractive -WindowStyle Hidden -Command "Add-Type -TypeDefinition ''using System;using System.Runtime.InteropServices;public class SW{ [DllImport(\"user32.dll\")] public static extern IntPtr FindWindow(string c,string w); [DllImport(\"user32.dll\")] public static extern IntPtr FindWindowEx(IntPtr p,IntPtr a,string c,string w); [DllImport(\"user32.dll\")] public static extern bool IsWindowVisible(IntPtr h); [DllImport(\"user32.dll\")] public static extern IntPtr SendMessage(IntPtr h,uint m,IntPtr w,IntPtr l); }''; $$p=[SW]::FindWindow(''Progman'',$$null); $$d=[SW]::FindWindowEx($$p,[IntPtr]::Zero,''SHELLDLL_DefView'',$$null); if($$d -ne [IntPtr]::Zero){ $$l=[SW]::FindWindowEx($$d,[IntPtr]::Zero,''SysListView32'',$$null); if($$l -ne [IntPtr]::Zero -and -not [SW]::IsWindowVisible($$l)){ [void][SW]::SendMessage($$d,0x0111,[IntPtr]0x7402,[IntPtr]::Zero) } }"'
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  IfSilent +3 0
  MessageBox MB_YESNO|MB_ICONQUESTION "是否同时删除星空工作台的本地配置、星域布局与图标缓存？$\r$\n（点击“否”可保留配置，绝不会删除桌面原文件）" IDNO +2
  RMDir /r "$APPDATA\StellarWorkbench"
!macroend
