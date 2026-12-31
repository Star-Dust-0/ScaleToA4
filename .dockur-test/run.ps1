# ============================================================================
# windows-vm-test guest script - runs INSIDE the Windows 11 VM at first boot.
# Downloads the latest ScaleToA4 release, launches it on a real desktop and
# screenshots the main window and the success screen.
# ============================================================================
$ErrorActionPreference='Continue'
Add-Type -AssemblyName System.Windows.Forms,System.Drawing
Add-Type @"
using System;
using System.Runtime.InteropServices;
public class ScaleWin {
  [DllImport("kernel32.dll")] public static extern IntPtr GetConsoleWindow();
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr handle, int command);
}
"@
# Hide this console so the screenshots show only the app.
[ScaleWin]::ShowWindow([ScaleWin]::GetConsoleWindow(), 0) | Out-Null

function Shot($n){
  $b=[System.Windows.Forms.Screen]::PrimaryScreen.Bounds
  $bm=New-Object System.Drawing.Bitmap $b.Width,$b.Height
  $g=[System.Drawing.Graphics]::FromImage($bm)
  $g.CopyFromScreen($b.Location,[System.Drawing.Point]::Empty,$b.Size)
  $bm.Save("\\host.lan\Data\$n.png")
  "shot $n $($b.Width)x$($b.Height)"
}

# Wait for the interactive desktop: dockur runs this script during first boot,
# and the shell is not up until explorer and the start menu host exist.
for ($i = 0; $i -lt 90; $i++) {
  $shell = Get-Process explorer -ErrorAction SilentlyContinue
  $tray = Get-Process -Name 'StartMenuExperienceHost' -ErrorAction SilentlyContinue
  if ($shell -and $tray) { break }
  Start-Sleep 10
}
Start-Sleep 25
Shot 'desktop'

# Direct asset URL: no GitHub API call, so the shared VM IP cannot hit a rate limit.
$url = 'https://github.com/Star-Dust-0/ScaleToA4/releases/latest/download/ScaleToA4.exe'
"downloading: $url"
New-Item -ItemType Directory -Force C:\app | Out-Null
try {
  Invoke-WebRequest $url -OutFile C:\app\ScaleToA4.exe -MaximumRedirection 10
} catch {
  "ERROR: download failed: $($_.Exception.Message)"
  exit 1
}
"exe: C:\app\ScaleToA4.exe $((Get-Item C:\app\ScaleToA4.exe).Length) bytes"

# Software OpenGL (Mesa llvmpipe): the VM has no GPU, and egui needs GL 3.2.
$mesaUrl = 'https://github.com/pal1000/mesa-dist-win/releases/download/26.3.3/mesa3d-26.3.3-release-msvc.7z'
"downloading mesa: $mesaUrl"
try {
  Invoke-WebRequest $mesaUrl -OutFile C:\mesa.7z -MaximumRedirection 10
  New-Item -ItemType Directory -Force C:\mesa | Out-Null
  tar -xf C:\mesa.7z -C C:\mesa
  Get-ChildItem C:\mesa -Directory | % { "mesa dir: $($_.FullName)" }
  $dlls = Get-ChildItem C:\mesa -Recurse -Filter *.dll | ? { $_.FullName -match '\\x64\\' }
  "mesa dlls: $($dlls.Count)"
  $dlls | % { Copy-Item $_.FullName C:\app -Force }
} catch {
  "ERROR: mesa setup failed: $($_.Exception.Message)"
}
$env:GALLIUM_DRIVER = 'llvmpipe'
$env:LIBGL_ALWAYS_SOFTWARE = '1'
$env:MESA_GL_VERSION_OVERRIDE = '4.5'

# A sample US Letter PDF so the success screen can be shown.
New-Item -ItemType Directory -Force 'C:\Users\Administrator\Documents' | Out-Null
[IO.File]::WriteAllBytes('C:\Users\Administrator\Documents\sample.pdf', [Convert]::FromBase64String('JVBERi0xLjcKJcK1wrYKJSBXcml0dGVuIGJ5IE11UERGIDEuMjguMgoKMSAwIG9iago8PC9UeXBlL0NhdGFsb2cvUGFnZXMgMiAwIFIvSW5mbzw8L1Byb2R1Y2VyKE11UERGIDEuMjguMik+Pj4+CmVuZG9iagoKMiAwIG9iago8PC9UeXBlL1BhZ2VzL0NvdW50IDEvS2lkc1s0IDAgUl0+PgplbmRvYmoKCjMgMCBvYmoKPDwvRm9udDw8L2hlbHYgNSAwIFI+Pj4+CmVuZG9iagoKNCAwIG9iago8PC9UeXBlL1BhZ2UvTWVkaWFCb3hbMCAwIDYxMiA3OTJdL1JvdGF0ZSAwL1Jlc291cmNlcyAzIDAgUi9QYXJlbnQgMiAwIFIvQ29udGVudHNbNiAwIFIgNyAwIFIgOCAwIFJdPj4KZW5kb2JqCgo1IDAgb2JqCjw8L1R5cGUvRm9udC9TdWJ0eXBlL1R5cGUxL0Jhc2VGb250L0hlbHZldGljYS9FbmNvZGluZy9XaW5BbnNpRW5jb2Rpbmc+PgplbmRvYmoKCjYgMCBvYmoKPDwvTGVuZ3RoIDgzL0ZpbHRlci9GbGF0ZURlY29kZT4+CnN0cmVhbQp4nA3CLQ6AMAwGUN9T9AZ0P/1qCIIEM0dSR1BsCwIEhvND3qOHZqfA8gsMYZPIftNwtuvlKOydt1ETAqoJDmgUZHQkU1QomuVp90KL00ofpA4RwAplbmRzdHJlYW0KZW5kb2JqCgo3IDAgb2JqCjw8L0xlbmd0aCAxMTIvRmlsdGVyL0ZsYXRlRGVjb2RlPj4Kc3RyZWFtCnjaJYuxCsJgDIT3PEXewCR/cqEgDkIXNyFb6VRaHHRw8fkNysFx8H1Hb7oWKUtHGcJI43rR6bE/P6zKdfByjohh4hsiPb3bTFKgSIRtJgCmP4E3cRxt6+gNy8kkBkbb/Y9mP7Jf1rrRXHSnL2pnHOYKZW5kc3RyZWFtCmVuZG9iagoKOCAwIG9iago8PC9MZW5ndGggNDUvRmlsdGVyL0ZsYXRlRGVjb2RlPj4Kc3RyZWFtCnic4yrkMjFQACJTYyMFc0MjhaJULkM9U4VyrgwuAwUQDHJXCOYK5AIApYUH6wplbmRzdHJlYW0KZW5kb2JqCgp4cmVmCjAgOQowMDAwMDAwMDAwIDY1NTM1IGYgCjAwMDAwMDAwNDIgMDAwMDAgbiAKMDAwMDAwMDEyMCAwMDAwMCBuIAowMDAwMDAwMTcyIDAwMDAwIG4gCjAwMDAwMDAyMTMgMDAwMDAgbiAKMDAwMDAwMDMzMiAwMDAwMCBuIAowMDAwMDAwNDIxIDAwMDAwIG4gCjAwMDAwMDA1NzIgMDAwMDAgbiAKMDAwMDAwMDc1MyAwMDAwMCBuIAoKdHJhaWxlcgo8PC9TaXplIDkvUm9vdCAxIDAgUi9JRFs8QzJBMjFCQzI5M0MyQUZDMzhENzVDM0JBMzVDM0JGQzM+PEQ4N0I3MUQzNkVEQ0RBQTQ5RjQ4OTNFMzhGMUNDQjk1Pl0+PgpzdGFydHhyZWYKODY2CiUlRU9GCg=='))

$ws = New-Object -ComObject WScript.Shell

# 1) Main window
$main = Start-Process C:\app\ScaleToA4.exe -PassThru
Start-Sleep 25
$ws.SendKeys('{ESC}'); Start-Sleep 3
Get-Process | ? { $_.Name -match 'ScaleToA4' } | % { "proc: $($_.Name) id=$($_.Id) title='$($_.MainWindowTitle)' hwnd=$($_.MainWindowHandle)" }
$log = Join-Path $env:TEMP 'scaletoa4.log'
if (Test-Path $log) { "--- app log ---"; Get-Content $log }
Shot 'main'
Start-Sleep 2

# 2) Success screen: the app converts the file it is given and shows the result.
if (-not $main.HasExited) { $main.Kill() }
Start-Sleep 3
Start-Process C:\app\ScaleToA4.exe -ArgumentList 'C:\Users\Administrator\Documents\sample.pdf' | Out-Null
Start-Sleep 25
$ws.SendKeys('{ESC}'); Start-Sleep 3
"output file: $(Test-Path 'C:\Users\Administrator\Documents\sample_A4.pdf')"
if (Test-Path 'C:\Users\Administrator\Documents\sample_A4.pdf') { "output size: $((Get-Item 'C:\Users\Administrator\Documents\sample_A4.pdf').Length) bytes" }
Get-Process | ? { $_.Name -match 'ScaleToA4' } | ? { $_.MainWindowHandle -ne 0 } | % { "window: '$($_.MainWindowTitle)'" }
Shot 'success'
Get-Process | ? { $_.Name -match 'ScaleToA4' } | % { $_.Kill() }
"done"
