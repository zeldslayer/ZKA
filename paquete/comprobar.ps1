# Comprueba zka.exe en este equipo (T-101.1) y mide su velocidad con un archivo del usuario (Q39).
# Trabaja en una carpeta temporal propia, que borra al terminar. No usa la red.
# resultado.txt no lleva textos, patrones, nombres de archivo ni rutas.
param([string]$Corpus = "", [switch]$SinArchivo)
$ErrorActionPreference = "Stop"
$utf8 = New-Object System.Text.UTF8Encoding $false
[Console]::OutputEncoding = $utf8
Remove-Item Env:ZKA_PROJECT, Env:ZKA_LANG -ErrorAction SilentlyContinue

$here = $PSScriptRoot
$original = Join-Path $here "zka.exe"
$result = Join-Path $here "resultado.txt"
if (-not (Test-Path -LiteralPath $original)) { Write-Host "No está zka.exe: extrae todo el ZIP en una carpeta."; exit 1 }
Remove-Item -LiteralPath $result -Force -ErrorAction SilentlyContinue
if (Test-Path -LiteralPath $result) { Write-Host "Cierra resultado.txt y vuelve a empezar."; exit 1 }
if (-not $Corpus -and -not $SinArchivo) {
    Add-Type -AssemblyName System.Windows.Forms
    $window = New-Object System.Windows.Forms.Form -Property @{ TopMost = $true }
    $dialog = New-Object System.Windows.Forms.OpenFileDialog
    $dialog.Title = "Elige tu archivo de texto grande (Cancelar: comprobar sin medir la velocidad)"
    $dialog.Filter = "Texto (*.txt)|*.txt|Todos los archivos (*.*)|*.*"
    if ($dialog.ShowDialog($window) -eq "OK") { $Corpus = $dialog.FileName }
}
if ($Corpus -and -not (Test-Path -LiteralPath $Corpus -PathType Leaf)) { Write-Host "No encuentro ese archivo de texto."; exit 1 }
Get-ChildItem -LiteralPath $here -File | Unblock-File -ErrorAction SilentlyContinue

$root = Join-Path ([IO.Path]::GetTempPath()) ("ZKA prueba ñ " + [guid]::NewGuid().ToString("N").Substring(0, 8))
$programs = Join-Path $root "programa"
$work = Join-Path $root "otra carpeta"
New-Item -ItemType Directory -Path $programs, $work | Out-Null
$exe = Join-Path $programs "zka.exe"
Copy-Item -LiteralPath $original $exe

$lines = New-Object System.Collections.Generic.List[string]
$script:failures = 0
$complete = $false
function Say([string]$text) { $lines.Add($text); Write-Host $text }
function Clean([string]$text) {
    $name = if ($Corpus) { [IO.Path]::GetFileName($Corpus) }
    foreach ($private in $Corpus, $name, $root, $here, $env:USERPROFILE, $env:USERNAME) {
        if ($private) { $text = $text.Replace($private, "<...>") }
    }
    ($text -replace "\s+", " ").Trim()
}

# Ejecuta zka y devuelve código, salida, errores, segundos y MiB máximos.
function Zka([string[]]$arguments) {
    $start = New-Object System.Diagnostics.ProcessStartInfo
    $start.FileName = $exe
    $start.Arguments = ($arguments | ForEach-Object { '"' + $_ + '"' }) -join " "
    $start.WorkingDirectory = $work
    $start.UseShellExecute = $false
    $start.CreateNoWindow = $true
    $start.RedirectStandardOutput = $true
    $start.RedirectStandardError = $true
    $start.StandardOutputEncoding = $utf8
    $start.StandardErrorEncoding = $utf8
    $clock = [Diagnostics.Stopwatch]::StartNew()
    $process = [Diagnostics.Process]::Start($start)
    $output = $process.StandardOutput.ReadToEndAsync()
    $errors = $process.StandardError.ReadToEndAsync()
    $peak = 0
    while (-not $process.WaitForExit(20)) {
        try { $process.Refresh(); $peak = [Math]::Max($peak, $process.PeakWorkingSet64) } catch { }
    }
    $clock.Stop()
    $process.WaitForExit()
    [pscustomobject]@{
        Code = $process.ExitCode; Out = $output.Result; Err = $errors.Result
        Seconds = $clock.Elapsed.TotalSeconds; MiB = $peak / 1MB
    }
}
function Must([string[]]$arguments, [int]$code = 0) {
    $done = Zka $arguments
    if ($done.Code -ne $code) { throw "código $($done.Code) en vez de $code en «$($arguments[0..1] -join ' ')»: $($done.Err)" }
    $done
}
function Expect([bool]$condition, [string]$what) { if (-not $condition) { throw $what } }
function Check([string]$name, [scriptblock]$body) {
    try { & $body | Out-Null; Say "BIEN   $name" }
    catch { $script:failures++; Say ("FALLO  $name -- " + (Clean $_.Exception.Message)) }
}
function Number($value, [int]$decimals = 1) { $value.ToString("F$decimals", [Globalization.CultureInfo]::InvariantCulture) }

try {
    Say "ZKA: comprobación en este equipo"
    Say ("fecha: " + (Get-Date).ToString("yyyy-MM-dd HH:mm"))
    Say ("programa: " + (Zka @("--version")).Out.Trim())
    Say ("SHA-256: " + (Get-FileHash -LiteralPath $original -Algorithm SHA256).Hash.ToLower())
    $windows = Get-CimInstance Win32_OperatingSystem
    $cpu = @(Get-CimInstance Win32_Processor)[0]
    $me = New-Object Security.Principal.WindowsPrincipal ([Security.Principal.WindowsIdentity]::GetCurrent())
    $admin = $me.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
    $tools = @("cargo", "rustc", "cl", "python", "node") | Where-Object {
        # El Python de WindowsApps es un enlace a la Tienda que trae Windows, no una instalación.
        Get-Command $_ -CommandType Application -All -ErrorAction SilentlyContinue | Where-Object { $_.Source -notlike "*\WindowsApps\*" }
    }
    $runtime = Test-Path (Join-Path $env:windir "System32\vcruntime140.dll")
    $network = [Net.NetworkInformation.NetworkInterface]::GetIsNetworkAvailable()
    Say "Windows: $($windows.Caption) $($windows.Version) $($windows.OSArchitecture)"
    Say "procesador: $($cpu.Name.Trim()), $($cpu.NumberOfCores) núcleos"
    Say ("memoria: " + (Number ($windows.TotalVisibleMemorySize / 1MB)) + " GiB; PowerShell $($PSVersionTable.PSVersion)")
    Say "con permisos de administrador: $(if ($admin) { 'sí' } else { 'no' })"
    $list = (Get-Culture).TextInfo.ListSeparator
    $decimal = (Get-Culture).NumberFormat.NumberDecimalSeparator
    Say "separadores de Windows: listas «$list», decimal «$decimal»"
    Say "red conectada: $(if ($network) { 'sí' } else { 'no' })"
    Say "herramientas de desarrollo: $(if ($tools) { $tools -join ', ' } else { 'ninguna' })"
    Say "runtime de Visual C++ instalado: $(if ($runtime) { 'sí' } else { 'no' })"
    Say ""

    $first = "family`tpattern`tcount`twindows`tshare_percent`tper_100_graphemes"
    Check "SHA-256 igual al del paquete" {
        $expected = @(Get-Content -LiteralPath (Join-Path $here "SHA256.txt"))[0].Split(" ")[0]
        Expect ((Get-FileHash -LiteralPath $original -Algorithm SHA256).Hash -eq $expected) "no coincide"
    }
    Check "el proyecto se guarda junto al programa" {
        Must @("corpus", "text", "prueba", "banana")
        Expect (Test-Path -LiteralPath (Join-Path $programs "zka-project.zka")) "no está"
        $rows = (Must @("stats", "show", "prueba", "--plain")).Out -split "`n"
        Expect ($rows[0] -eq $first) "encabezado"
        Expect ($rows[1] -eq "n1`ta`t3`t6`t50.00000000`t50.00000000") "cifras de banana"
    }
    $texts = Join-Path $work "mis textos ñ"
    New-Item -ItemType Directory -Path $texts | Out-Null
    [IO.File]::WriteAllText((Join-Path $texts "uno.txt"), "El ñandú, ¿qué?`r`nAñade café.", $utf8)
    [IO.File]::WriteAllText((Join-Path $texts "dos.txt"), "cafe" + [char]0x301, $utf8)
    $project = Join-Path $work "proyecto ñ.zka"
    Check "carpeta de textos y proyecto en otra ruta" {
        Must @("--project", $project, "corpus", "import", "es", $texts)
        $rows = (Must @("--project", $project, "stats", "show", "es", "--pattern", "é", "--plain")).Out -split "`n"
        Expect ($rows[1].StartsWith("n1`té`t3`t31`t")) "conteo de é"
    }
    $before = (Zka @("--project", $project, "stats", "show", "es", "--family", "n2", "--plain")).Out
    Check "mezcla y comparación" {
        Must @("--project", $project, "corpus", "text", "otro", "banana")
        Must @("--project", $project, "compose", "mix", "mezcla", "es=70", "otro=30")
        Must @("--project", $project, "stats", "compare", "es", "compose:mezcla")
    }
    Check "exportar CSV, TSV y HTML" {
        foreach ($file in "t.csv", "t.tsv", "t.html") { Must @("--project", $project, "stats", "export", "es", (Join-Path $work $file)) }
        $table = @(Import-Csv -LiteralPath (Join-Path $work "t.csv") -Encoding UTF8 | Where-Object { $_.family -eq "n2" })
        Expect ($table.Count -eq (($before.Trim() -split "`n").Count - 1)) "filas del CSV"
        $html = [IO.File]::ReadAllText((Join-Path $work "t.html"), $utf8)
        Expect ($html.TrimEnd().EndsWith("</html>") -and $html -notmatch "<script") "informe HTML"
    }
    Check "JSON a otro proyecto, con las mismas cifras" {
        $json = Join-Path $work "es.json"
        $other = Join-Path $work "otro.zka"
        Must @("--project", $project, "profile", "export", "es", $json)
        Expect (([IO.File]::ReadAllText($json, $utf8) | ConvertFrom-Json).format -eq "ZKA-EXCHANGE") "formato"
        Must @("--project", $other, "profile", "import", $json)
        Expect ((Zka @("--project", $other, "stats", "show", "es", "--family", "n2", "--plain")).Out -ceq $before) "cifras distintas"
    }
    Check "respaldo ZIP, restauración y verificación" {
        $zip = Join-Path $work "respaldo.zip"
        $restored = Join-Path $work "restaurado.zka"
        Must @("--project", $project, "project", "export", $zip)
        Must @("--project", $restored, "project", "import", $zip)
        Must @("--project", $restored, "project", "verify")
        Expect ((Zka @("--project", $restored, "stats", "show", "es", "--family", "n2", "--plain")).Out -ceq $before) "cifras distintas"
    }
    Check "mover el proyecto de carpeta" {
        $moved = Join-Path $root "movido.zka"
        Move-Item -LiteralPath $project $moved
        Expect ((Must @("--project", $moved, "stats", "show", "es", "--family", "n2", "--plain")).Out -ceq $before) "cifras distintas"
    }
    Check "un texto no válido se rechaza sin guardar nada" {
        $bad = Join-Path $work "malo.txt"
        [IO.File]::WriteAllBytes($bad, [byte[]](0x61, 0xFF, 0x62))
        $none = Join-Path $work "nada.zka"
        Must @("--project", $none, "corpus", "import", "malo", $bad) 4
        Expect (-not (Test-Path -LiteralPath $none)) "dejó un proyecto"
    }
    Check "mensajes en inglés" { Expect ((Must @("--lang", "en", "corpus", "list")).Out.StartsWith("name")) "idioma" }

    if ($Corpus) {
        Say ""
        Say "velocidad, con tu archivo (cada línea, un documento)"
        $size = (Get-Item -LiteralPath $Corpus).Length
        Say ("tamaño: " + (Number ($size / 1MB)) + " MiB")
        Say "K; segundos; MB/s; memoria MiB; proyecto MiB; ocupadas; concentración; partición mín/máx; pliegue mín/máx (F=10)"
        $stores = @()
        foreach ($k in 32, 64, 128, 256, 256, 256) {
            $store = Join-Path $work "k$k-$($stores.Count).zka"
            $stores += $store
            $run = Must @("--project", $store, "corpus", "import", "c", $Corpus, "--lines", "--partitions", "$k")
            $json = Join-Path $work "k.json"
            Must @("--project", $store, "profile", "export", "c", $json, "--overwrite") | Out-Null
            $found = [regex]::Matches([IO.File]::ReadAllText($json, $utf8), '"index":(\d+),"documents":"\d+","unique":"\d+","graphemes":"(\d+)"')
            $parts = @(); $folds = @(0.0) * 10
            foreach ($match in $found) {
                $graphemes = [double]$match.Groups[2].Value
                $folds[[int]$match.Groups[1].Value % 10] += $graphemes
                if ($graphemes -gt 0) { $parts += $graphemes }
            }
            $sum = 0.0; $squares = 0.0
            foreach ($part in $parts) { $sum += $part; $squares += $part * $part }
            $p = $parts | Measure-Object -Minimum -Maximum
            $f = $folds | Measure-Object -Minimum -Maximum
            Say (@($k, (Number $run.Seconds), (Number ($size / 1e6 / $run.Seconds)), (Number $run.MiB 0),
                (Number ((Get-Item -LiteralPath $store).Length / 1MB)), $parts.Count, (Number ($sum * $sum / $squares) 2),
                "$($p.Minimum)/$($p.Maximum)", "$($f.Minimum)/$($f.Maximum)") -join "; ")
        }
        $last = $stores[-1]
        $summary = (Must @("--project", $last, "corpus", "list")).Out.Trim() -split "`n"
        $cells = $summary[1].Trim() -split "\s+"
        Say "documentos: $($cells[-2]); grafemas: $($cells[-1])"
        $counted = foreach ($family in "n1", "n2", "n3", "s1") {
            $rows = (Must @("--project", $last, "stats", "show", "c", "--family", $family, "--plain")).Out
            "$family $(($rows.Trim() -split "`n").Count - 1)"
        }
        Say ("patrones distintos: " + ($counted -join ", "))
        Say "orden; segundos; memoria MiB"
        $steps = [ordered]@{
            "un solo documento"    = @("--project", (Join-Path $work "entero.zka"), "corpus", "import", "c", $Corpus)
            "consultar parejas"    = @("--project", $last, "stats", "show", "c", "--family", "n2")
            "informe HTML"         = @("--project", $last, "stats", "export", "c", (Join-Path $work "g.html"))
            "CSV completo"         = @("--project", $last, "stats", "export", "c", (Join-Path $work "g.csv"))
            "exportar JSON"        = @("--project", $last, "profile", "export", "c", (Join-Path $work "g.json"))
            "importar JSON"        = @("--project", (Join-Path $work "g.zka"), "profile", "import", (Join-Path $work "g.json"))
            "respaldo ZIP"         = @("--project", $last, "project", "export", (Join-Path $work "g.zip"))
            "verificar"            = @("--project", $last, "project", "verify")
        }
        foreach ($name in $steps.Keys) {
            $run = Must $steps[$name]
            Say "$name; $(Number $run.Seconds 2); $(Number $run.MiB 0)"
        }
        Check "las cifras no dependen de K" {
            $all = foreach ($store in $stores[0], $last) { (Must @("--project", $store, "stats", "show", "c", "--family", "n3", "--plain")).Out }
            Expect ($all[0] -ceq $all[1]) "cifras distintas"
        }
    }
    $complete = $true
}
catch {
    $script:failures++
    Say ("FALLO  la comprobación se interrumpió -- " + (Clean $_.Exception.Message))
}
finally {
    # Primero borrar: el proyecto temporal contiene combinaciones de letras del corpus.
    Remove-Item -LiteralPath $root -Recurse -Force -ErrorAction SilentlyContinue
    Say ""
    if (Test-Path -LiteralPath $root) { $script:failures++; Say "FALLO  no se pudieron borrar los archivos temporales" }
    $verdict = if ($script:failures) { "$script:failures fallos" } elseif ($complete) { "todo bien" } else { "interrumpido" }
    Say "RESULTADO: $verdict"
    [IO.File]::WriteAllLines($result, $lines, (New-Object System.Text.UTF8Encoding $true))
}
$table = @{ ";." = "punto-y-coma-punto-decimal.csv"; ";," = "coma-decimal.csv"; ",." = "punto-decimal.csv" }["$list$decimal"]
Write-Host $(if ($table) { "Para probar Excel, abre excel\$table" } else { "Ninguna tabla de la carpeta excel usa los separadores de tu Windows." })
Write-Host "Guardado en resultado.txt, en la carpeta del programa."
exit $script:failures
