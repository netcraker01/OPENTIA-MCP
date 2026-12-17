<#
.SYNOPSIS
  Prueba de humo stdio de opentia-mcp para Windows. Sin Python y sin red.

.DESCRIPTION
  Lanza el binario, habla JSON-RPC por stdin/stdout y comprueba: handshake,
  lista de herramientas (solo validate_scl y analyze_program), una llamada
  válida y una herramienta desconocida. Sale con código 0 si todo pasa.

.PARAMETER Binary
  Ruta al ejecutable. Por defecto: target\release\opentia-mcp.exe del repo.

.EXAMPLE
  powershell -NoProfile -ExecutionPolicy Bypass -File tools\smoke_mcp.ps1
#>
param([string]$Binary)

$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"

if (-not $Binary) {
    $root = Split-Path -Parent $PSScriptRoot
    $Binary = Join-Path $root "target\release\opentia-mcp.exe"
}
if (-not (Test-Path $Binary)) {
    Write-Output "FAIL binario no encontrado: $Binary"
    exit 2
}

$psi = New-Object System.Diagnostics.ProcessStartInfo
$psi.FileName = (Resolve-Path $Binary).Path
$psi.RedirectStandardInput = $true
$psi.RedirectStandardOutput = $true
$psi.RedirectStandardError = $true
$psi.UseShellExecute = $false
$psi.CreateNoWindow = $true
$proc = [System.Diagnostics.Process]::Start($psi)

$results = New-Object System.Collections.ArrayList
function Add-Check([string]$Name, [bool]$Ok) {
    [void]$results.Add([pscustomobject]@{ Name = $Name; Ok = $Ok })
}
function Send-Msg($Message) {
    $proc.StandardInput.WriteLine((ConvertTo-Json $Message -Depth 12 -Compress))
    $proc.StandardInput.Flush()
}
function Read-Msg() {
    $task = $proc.StandardOutput.ReadLineAsync()
    if (-not $task.Wait(20000)) { throw "timeout esperando respuesta en stdout" }
    if ($null -eq $task.Result) { throw "stdout cerrado por el servidor" }
    return ($task.Result | ConvertFrom-Json)
}

$src = "FUNCTION_BLOCK FB`nVAR`n x : BOOL;`nEND_VAR`n x := TRUE;`nEND_FUNCTION_BLOCK`n"
$callArgs = @{ source = $src; profile = "scl_subset_v1" }

try {
    Send-Msg @{ jsonrpc = "2.0"; id = 1; method = "initialize"; params = @{
        protocolVersion = "2025-06-18"; capabilities = @{}
        clientInfo = @{ name = "smoke-ps1"; version = "1" } } }
    $init = Read-Msg
    Add-Check "initialize responde" ($null -ne $init.result)
    Send-Msg @{ jsonrpc = "2.0"; method = "notifications/initialized" }

    Send-Msg @{ jsonrpc = "2.0"; id = 2; method = "tools/list"; params = @{} }
    $names = @((Read-Msg).result.tools | ForEach-Object { $_.name })
    Add-Check "solo validate_scl y analyze_program" (($names -join ",") -eq "validate_scl,analyze_program")

    Send-Msg @{ jsonrpc = "2.0"; id = 3; method = "tools/call"; params = @{ name = "validate_scl"; arguments = $callArgs } }
    $r = (Read-Msg).result
    Add-Check "validate_scl sin isError" ($r.isError -eq $false)
    Add-Check "validate_scl status OK" ($r.structuredContent.status -eq "OK")

    Send-Msg @{ jsonrpc = "2.0"; id = 4; method = "tools/call"; params = @{ name = "no_existe"; arguments = $callArgs } }
    $r = (Read-Msg).result
    Add-Check "tool desconocida -> UNKNOWN_TOOL" (($r.isError -eq $true) -and ($r.structuredContent.error.code -eq "UNKNOWN_TOOL"))
}
catch {
    Add-Check ("excepción: " + $_.Exception.Message) $false
}
finally {
    try { $proc.StandardInput.Close() } catch { }
    if (-not $proc.WaitForExit(5000)) { $proc.Kill() }
}

foreach ($c in $results) {
    if ($c.Ok) { Write-Output ("PASS " + $c.Name) } else { Write-Output ("FAIL " + $c.Name) }
}
$failed = @($results | Where-Object { -not $_.Ok }).Count
if ($failed -eq 0) {
    Write-Output ("RESULT OK (" + $results.Count + "/" + $results.Count + ")")
    exit 0
}
Write-Output ("RESULT FAILED (" + $failed + " de " + $results.Count + ")")
exit 1
