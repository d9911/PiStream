param(
    [ValidateSet('help','doctor','setup','dev','build','local','run','start','cli','check','test','lint','fmt','fmt-check','release')]
    [string]$Action = 'help',
    [string]$PythonExe = 'python',
    [string]$Version = ''
)
$ErrorActionPreference = 'Stop'
if ($Action -eq 'release') {
    & $PythonExe (Join-Path $PSScriptRoot 'scripts/release.py') bump $Version
    exit $LASTEXITCODE
}
& $PythonExe (Join-Path $PSScriptRoot 'scripts/project.py') $Action
exit $LASTEXITCODE
