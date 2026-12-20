# Read-only Windows UI Automation (UIA) reader for native_smoke's a11y
# scenario. It reads the accessibility tree of ONE window: the window the
# harness's own child process reported, and nothing else.
#
# Safety (owner ruling, recorded in CLAUDE.md "Operating stance"):
# - It never sends input, sets focus, invokes a pattern, touches the
#   clipboard or changes the foreground. It only reads properties.
# - It starts from the window handle the child reported, never from a desktop
#   search, so no other application's window is enumerated.
# - Before reading the tree it validates the process identity: the window
#   belongs to the expected process ID, that process is a child of the
#   harness process and runs the harness executable, and the window has the
#   expected title. Every element read is checked against the process ID.
# - Any mismatch or unexpected error aborts the whole read.
#
# Windows PowerShell 5.1 runs it through -EncodedCommand. Input comes from
# environment variables; output is one line of ASCII JSON on stdout.

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version 2

function Write-Result($value) {
    $json = ConvertTo-Json -InputObject $value -Depth 6 -Compress
    # ASCII only, so no console code page can alter it.
    $escaped = [regex]::Replace($json, '[^\x00-\x7F]', {
        param($match)
        '\u{0:x4}' -f [int][char]$match.Value
    })
    [Console]::Out.WriteLine($escaped)
}

try {
    $target = [int]$env:VFA_UIA_PID
    $parent = [int]$env:VFA_UIA_PARENT
    $hwnd = [int64]$env:VFA_UIA_HWND
    $title = [string]$env:VFA_UIA_TITLE
    $executable = [string]$env:VFA_UIA_EXE
    if ($target -le 0 -or $parent -le 0 -or $hwnd -eq 0 -or -not $title -or -not $executable) {
        throw 'incomplete probe input'
    }

    # Process identity, read for the target process ID only.
    $process = Get-CimInstance -ClassName Win32_Process -Filter "ProcessId = $target"
    if ($null -eq $process) { throw 'the target process is not running' }
    if ([int]$process.ParentProcessId -ne $parent) {
        throw 'the target process is not a child of the harness'
    }
    if (-not [string]::Equals([string]$process.ExecutablePath, $executable,
            [StringComparison]::OrdinalIgnoreCase)) {
        throw 'the target process does not run the harness executable'
    }

    Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
    $window = [System.Windows.Automation.AutomationElement]::FromHandle([IntPtr]$hwnd)
    $current = $window.Current
    if ($current.ProcessId -ne $target) { throw 'the window belongs to another process' }
    if ([int64]$current.NativeWindowHandle -ne $hwnd) { throw 'the window handle does not match' }
    if ($current.Name -ne $title) { throw 'the window title does not match' }

    $walker = [System.Windows.Automation.TreeWalker]::ControlViewWalker
    $selectionItem = [System.Windows.Automation.SelectionItemPattern]::Pattern
    $nodes = New-Object System.Collections.Generic.List[object]
    $stack = New-Object System.Collections.Generic.Stack[object]
    $stack.Push(@($window, 0))
    while ($stack.Count -gt 0) {
        if ($nodes.Count -ge 2000) { throw 'the tree has more than 2000 elements' }
        $entry = $stack.Pop()
        $element = $entry[0]
        $depth = $entry[1]
        $info = $element.Current
        if ($info.ProcessId -ne $target) { throw 'an element belongs to another process' }
        $selected = $null
        $pattern = $null
        if ($element.TryGetCurrentPattern($selectionItem, [ref]$pattern)) {
            $selected = [bool]$pattern.Current.IsSelected
        }
        $nodes.Add([ordered]@{
            depth     = $depth
            type      = $info.ControlType.ProgrammaticName
            name      = $info.Name
            focus     = [bool]$info.HasKeyboardFocus
            focusable = [bool]$info.IsKeyboardFocusable
            enabled   = [bool]$info.IsEnabled
            selected  = $selected
        })
        # Children only: the walk never leaves the window's subtree. They
        # are pushed in reverse so the output keeps document order.
        $children = New-Object System.Collections.Generic.List[object]
        $child = $walker.GetFirstChild($element)
        while ($null -ne $child) {
            $children.Add($child)
            $child = $walker.GetNextSibling($child)
        }
        for ($i = $children.Count - 1; $i -ge 0; $i--) {
            $stack.Push(@($children[$i], ($depth + 1)))
        }
    }

    Write-Result ([ordered]@{
        identity = [ordered]@{
            process_id_matches      = $true
            parent_matches          = $true
            executable_matches      = $true
            window_handle_matches   = $true
            title_matches           = $true
            window_class            = $current.ClassName
            every_element_same_pid  = $true
        }
        nodes = $nodes
    })
    exit 0
} catch {
    Write-Result ([ordered]@{ error = $_.Exception.Message })
    exit 1
}
