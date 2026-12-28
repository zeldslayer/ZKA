$ErrorActionPreference="Continue"
[Console]::OutputEncoding=[Text.Encoding]::UTF8
cargo build -q --release --bin zka
New-Item -ItemType Directory -Force "$env:RUNNER_TEMP\prueba ñ" | Out-Null
Copy-Item target\release\zka.exe "$env:RUNNER_TEMP\prueba ñ"
Set-Location "$env:RUNNER_TEMP\prueba ñ"
Write-Host '>>> Unblock-File .\zka.exe'
Unblock-File .\zka.exe
Write-Host '>>> Set-Alias zka "$PWD\zka.exe"'
Set-Alias zka "$PWD\zka.exe"
Write-Host '>>> New-Item -ItemType Directory -Force "mis textos\diario"'
New-Item -ItemType Directory -Force "mis textos\diario"
Write-Host '>>> Set-Content -Path "mis textos\diario\lunes.txt" -Encoding utf8 -NoNewline -Value "Hoy he probado el teclado nuevo. La mesa está más ordenada."'
Set-Content -Path "mis textos\diario\lunes.txt" -Encoding utf8 -NoNewline -Value "Hoy he probado el teclado nuevo. La mesa está más ordenada."
Write-Host '>>> Set-Content -Path "mis textos\diario\martes.txt" -Encoding utf8 -NoNewline -Value "Mañana practicaré otra vez, sin mirar las teclas."'
Set-Content -Path "mis textos\diario\martes.txt" -Encoding utf8 -NoNewline -Value "Mañana practicaré otra vez, sin mirar las teclas."
Write-Host '>>> Set-Content -Path "mis textos\notas.txt" -Encoding utf8 -Value "comprar café", "llamar a Ana", "revisar el informe", "pagar la luz"'
Set-Content -Path "mis textos\notas.txt" -Encoding utf8 -Value "comprar café", "llamar a Ana", "revisar el informe", "pagar la luz"
Write-Host '>>> Set-Content -Path "mis textos\cartas.txt" -Encoding utf8 -NoNewline -Value "Querida Marta: gracias por tu carta."'
Set-Content -Path "mis textos\cartas.txt" -Encoding utf8 -NoNewline -Value "Querida Marta: gracias por tu carta."
Write-Host '>>> zka corpus import diario "mis textos\diario"'
zka corpus import diario "mis textos\diario"
Write-Host "[$LASTEXITCODE]"
Write-Host '>>> zka corpus import notas "mis textos\notas.txt" --lines'
zka corpus import notas "mis textos\notas.txt" --lines
Write-Host "[$LASTEXITCODE]"
Write-Host '>>> zka corpus list'
zka corpus list
Write-Host "[$LASTEXITCODE]"
Write-Host '>>> # zka corpus import antiguo "mis textos\viejo.txt" --encoding windows-1252'
# zka corpus import antiguo "mis textos\viejo.txt" --encoding windows-1252
Write-Host '>>> # zka corpus add antiguo "mis textos\diario"'
# zka corpus add antiguo "mis textos\diario"
Write-Host '>>> zka profile show diario'
zka profile show diario
Write-Host "[$LASTEXITCODE]"
Write-Host '>>> zka stats show diario --family n2 --limit 5 --decimals 2'
zka stats show diario --family n2 --limit 5 --decimals 2
Write-Host "[$LASTEXITCODE]"
Write-Host '>>> zka stats show diario --pattern "á"'
zka stats show diario --pattern "á"
Write-Host "[$LASTEXITCODE]"
Write-Host '>>> zka stats show diario --limit 5 --decimals 2'
zka stats show diario --limit 5 --decimals 2
Write-Host "[$LASTEXITCODE]"
Write-Host '>>> zka stats compare diario notas --limit 5 --decimals 2'
zka stats compare diario notas --limit 5 --decimals 2
Write-Host "[$LASTEXITCODE]"
Write-Host '>>> zka compose mix mezcla diario=70 notas=30'
zka compose mix mezcla diario=70 notas=30
Write-Host "[$LASTEXITCODE]"
Write-Host '>>> zka compose list'
zka compose list
Write-Host "[$LASTEXITCODE]"
Write-Host '>>> zka stats show compose:mezcla --limit 5 --decimals 2'
zka stats show compose:mezcla --limit 5 --decimals 2
Write-Host "[$LASTEXITCODE]"
Write-Host '>>> zka corpus add diario "mis textos\cartas.txt"'
zka corpus add diario "mis textos\cartas.txt"
Write-Host "[$LASTEXITCODE]"
Write-Host '>>> zka corpus list'
zka corpus list
Write-Host "[$LASTEXITCODE]"
Write-Host '>>> zka project verify'
zka project verify
Write-Host "[$LASTEXITCODE]"
Write-Host '>>> zka project backup copia.zka'
zka project backup copia.zka
Write-Host "[$LASTEXITCODE]"
Write-Host '>>> zka --project copia.zka corpus list'
zka --project copia.zka corpus list
Write-Host "[$LASTEXITCODE]"
Write-Host '>>> zka corpus delete notas@1'
zka corpus delete notas@1
Write-Host "[$LASTEXITCODE]"
Write-Host '>>> zka stats export diario informe.html'
zka stats export diario informe.html
Write-Host "[$LASTEXITCODE]"
Write-Host '>>> zka stats export diario diario-excel.csv --delimiter semicolon'
zka stats export diario diario-excel.csv --delimiter semicolon
Write-Host "[$LASTEXITCODE]"
Write-Host '>>> zka stats export diario diario.csv'
zka stats export diario diario.csv
Write-Host "[$LASTEXITCODE]"
Write-Host '>>> zka profile export diario diario.json'
zka profile export diario diario.json
Write-Host "[$LASTEXITCODE]"
Write-Host '>>> zka --project otro.zka profile import diario.json'
zka --project otro.zka profile import diario.json
Write-Host "[$LASTEXITCODE]"
Write-Host '>>> zka --project otro.zka corpus list'
zka --project otro.zka corpus list
Write-Host "[$LASTEXITCODE]"
Write-Host '>>> zka project export respaldo.zip'
zka project export respaldo.zip
Write-Host "[$LASTEXITCODE]"
Write-Host '>>> zka --project restaurado.zka project import respaldo.zip'
zka --project restaurado.zka project import respaldo.zip
Write-Host "[$LASTEXITCODE]"
Write-Host '>>> zka --project restaurado.zka corpus list'
zka --project restaurado.zka corpus list
Write-Host "[$LASTEXITCODE]"
Write-Host '>>> Set-Content -Path ajena.csv -Encoding utf8 -Value "pattern;share_percent", "e;12,5", "t;9,1", "a;11"'
Set-Content -Path ajena.csv -Encoding utf8 -Value "pattern;share_percent", "e;12,5", "t;9,1", "a;11"
Write-Host '>>> zka stats import ajena ajena.csv --source "Tabla inventada para la guía"'
zka stats import ajena ajena.csv --source "Tabla inventada para la guía"
Write-Host "[$LASTEXITCODE]"
Write-Host '>>> zka stats list'
zka stats list
Write-Host "[$LASTEXITCODE]"
Write-Host '>>> zka stats compare diario external:ajena --limit 5 --decimals 2'
zka stats compare diario external:ajena --limit 5 --decimals 2
Write-Host "[$LASTEXITCODE]"
Get-ChildItem -Recurse -Name
exit 0