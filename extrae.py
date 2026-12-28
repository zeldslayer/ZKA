import re
s=open('docs/USO.md',encoding='utf-8').read(); b=re.findall(r'```powershell\n(.*?)```',s,re.S)
o=['$ErrorActionPreference="Continue"','[Console]::OutputEncoding=[Text.Encoding]::UTF8','cargo build -q --release --bin zka','New-Item -ItemType Directory -Force "$env:RUNNER_TEMP\\prueba ñ" | Out-Null','Copy-Item target\\release\\zka.exe "$env:RUNNER_TEMP\\prueba ñ"','Set-Location "$env:RUNNER_TEMP\\prueba ñ"']
for x in b:
    for l in x.strip().split('\n'):
        o+=["Write-Host '>>> "+l.replace("'","''")+"'",l]
        if l.startswith('zka'): o+=['Write-Host "[$LASTEXITCODE]"']
o+=['Get-ChildItem -Recurse -Name','exit 0']
open('guia.ps1','w',encoding='utf-8-sig').write('\n'.join(o))
