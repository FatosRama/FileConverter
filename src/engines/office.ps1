# Converts one file with Microsoft Office through COM automation.
# Inputs come from environment variables (never pasted into the script text),
# so file names with quotes or other special characters are safe:
#   FC_APP    word | excel | powerpoint
#   FC_IN     absolute input path
#   FC_OUT    absolute output path
#   FC_FORMAT Office SaveAs format code (-1 = Excel PDF export)
#   FC_PIDFILE where to write the Office process id, so the caller can close
#             Office if this conversion hangs and gets stopped

$ErrorActionPreference = 'Stop'
$app = $env:FC_APP
$in = $env:FC_IN
$out = $env:FC_OUT
$fmt = [int]$env:FC_FORMAT

$processName = @{ word = 'WINWORD'; excel = 'EXCEL'; powerpoint = 'POWERPNT' }[$app]
$before = @(Get-Process $processName -ErrorAction SilentlyContinue | ForEach-Object Id)

function Save-OfficePid {
    if (-not $env:FC_PIDFILE) { return }
    $started = Get-Process $processName -ErrorAction SilentlyContinue |
        Where-Object { $before -notcontains $_.Id } | Select-Object -First 1
    if ($started) { Set-Content -Path $env:FC_PIDFILE -Value $started.Id }
}

$office = $null
$file = $null
try {
    switch ($app) {
        'word' {
            $office = New-Object -ComObject Word.Application
            Save-OfficePid
            $office.Visible = $false
            $office.DisplayAlerts = 0   # wdAlertsNone
            if ([IO.Path]::GetExtension($in) -eq '.pdf') {
                # The "Word will now convert your PDF" prompt ignores DisplayAlerts
                # and would wait forever on a hidden window. This per-user Word
                # setting turns it off.
                $key = "HKCU:\Software\Microsoft\Office\$($office.Version)\Word\Options"
                if (-not (Test-Path $key)) { New-Item -Path $key -Force | Out-Null }
                Set-ItemProperty -Path $key -Name 'DisableConvertPdfWarning' -Value 1 -Type DWord
            }
            # If Word was ever force-closed while opening this file, it now
            # asks "it caused a serious error, open anyway?", which is another
            # hidden prompt. Forget that flag for this one file only.
            $disabled = "HKCU:\Software\Microsoft\Office\$($office.Version)\Word\Resiliency\DisabledItems"
            if (Test-Path $disabled) {
                $item = Get-Item $disabled
                foreach ($name in $item.GetValueNames()) {
                    $data = $item.GetValue($name)
                    if ($data -is [byte[]] -and [Text.Encoding]::Unicode.GetString($data).ToLowerInvariant().Contains($in.ToLowerInvariant())) {
                        Remove-ItemProperty -Path $disabled -Name $name
                    }
                }
            }
            # Open(FileName, ConfirmConversions, ReadOnly, AddToRecentFiles)
            $file = $office.Documents.Open($in, $false, $true, $false)
            $file.SaveAs2($out, $fmt)
        }
        'excel' {
            $office = New-Object -ComObject Excel.Application
            Save-OfficePid
            $office.Visible = $false
            $office.DisplayAlerts = $false
            # Open(FileName, UpdateLinks, ReadOnly)
            $file = $office.Workbooks.Open($in, 0, $true)
            if ($fmt -eq -1) { $file.ExportAsFixedFormat(0, $out) } else { $file.SaveAs($out, $fmt) }
        }
        'powerpoint' {
            $office = New-Object -ComObject PowerPoint.Application
            Save-OfficePid
            # Open(FileName, ReadOnly, Untitled, WithWindow) - no window is shown
            $file = $office.Presentations.Open($in, -1, 0, 0)
            $file.SaveAs($out, $fmt)
        }
        default { throw "Unknown Office app '$app'" }
    }
}
catch {
    [Console]::Error.WriteLine($_.Exception.Message)
    $failed = $true
}
finally {
    if ($file) {
        try { if ($app -eq 'powerpoint') { $file.Close() } else { $file.Close($false) } } catch {}
    }
    if ($office) {
        # PowerPoint (and sometimes Word/Excel) reuse a window the user already
        # has open. Only quit if we're not closing someone's open documents.
        $open = 0
        try {
            switch ($app) {
                'word' { $open = $office.Documents.Count }
                'excel' { $open = $office.Workbooks.Count }
                'powerpoint' { $open = $office.Presentations.Count }
            }
        } catch {}
        if ($open -eq 0) { try { $office.Quit() } catch {} }
        [void][Runtime.InteropServices.Marshal]::ReleaseComObject($office)
    }
}
if ($failed) { exit 1 }
exit 0
