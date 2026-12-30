# Instala a última versão publicada, atualiza com o instalador novo do jeito que o app faz e testa o app instalado.
$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force telas, $env:RUNNER_TEMP/antes | Out-Null
$novo = Resolve-Path "app/pronto/JRUST.Studio_$($env:VERSAO)_x64-setup.exe"
$chave = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\JRUST Studio'

function Espera($oque, $segundos, $teste) {
  for ($i = 0; $i -lt $segundos; $i++) { $r = & $teste; if ($r) { return $r }; Start-Sleep 1 }
  throw "Não aconteceu em ${segundos}s: $oque"
}
# o WebView2 antigo precisa sair também: um processo aberto ignora os argumentos do próximo
function Fecha { Get-Process jrust-studio, msedgewebview2 -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue; Start-Sleep 3 }

gh release download --repo $env:GITHUB_REPOSITORY --pattern '*_x64-setup.exe' --dir $env:RUNNER_TEMP/antes
if ($LASTEXITCODE) { throw 'Não baixei a versão publicada' }
Start-Process (Get-Item $env:RUNNER_TEMP/antes/*.exe) -ArgumentList '/S' -Wait
$antes = (Get-ItemProperty $chave).DisplayVersion
"Instalada antes: $antes"

# os mesmos argumentos de up_instala, em atualiza.rs
# sem -Wait: ele esperaria também o app, que o instalador abre no fim
$p = Start-Process $novo -ArgumentList '/UPDATE', '/P', '/R' -PassThru
if (-not $p.WaitForExit(180000)) { throw 'O instalador não terminou em 3 minutos' }
Espera 'a versão nova ficar registrada' 60 { (Get-ItemProperty $chave).DisplayVersion -eq $env:VERSAO } | Out-Null
"Atualizada para: $((Get-ItemProperty $chave).DisplayVersion)"
Espera 'o instalador abrir o app' 60 { Get-Process jrust-studio -ErrorAction SilentlyContinue } | Out-Null
Fecha

$pasta = (Get-ItemProperty $chave).InstallLocation.Trim('"')
$env:JRUST_RAIZ = "$env:RUNNER_TEMP\JRUST teste"
$env:WEBVIEW2_USER_DATA_FOLDER = "$env:RUNNER_TEMP\webview"
$env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = '--remote-debugging-port=9222'
Start-Process "$pasta\jrust-studio.exe"
node .github/testes/instalado.mjs
$falhou = $LASTEXITCODE
if ($falhou) {
  Get-CimInstance Win32_Process -Filter "Name='jrust-studio.exe' or Name='msedgewebview2.exe'" | Select-Object Name, CommandLine | Format-List | Out-String -Width 600
  Add-Type -AssemblyName System.Windows.Forms, System.Drawing
  $b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
  $i = New-Object System.Drawing.Bitmap $b.Width, $b.Height
  [System.Drawing.Graphics]::FromImage($i).CopyFromScreen(0, 0, 0, 0, $i.Size)
  $i.Save("$PWD/telas/area-de-trabalho.png")
}
Fecha
if ($falhou) { exit 1 }

Start-Process "$pasta\uninstall.exe" -ArgumentList '/S' -Wait
Espera 'desinstalar' 60 { -not (Test-Path "$pasta\jrust-studio.exe") } | Out-Null
'Desinstalado'
