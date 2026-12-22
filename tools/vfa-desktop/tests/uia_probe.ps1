# Read-only Windows UI Automation (UIA) reader for native_smoke's a11y and
# app_launch scenarios. It reads the accessibility tree of ONE window of the
# process the harness started, and nothing else.
#
# Safety (owner ruling, recorded in CLAUDE.md "Operating stance"):
# - It never sends input or a window message of its own, sets focus, invokes a
#   pattern, touches the clipboard or changes the foreground. It only reads
#   properties; UIA itself asks the window for its accessibility provider.
# - a11y: it starts from the window handle the child reported.
# - app_launch: the shipped application reports nothing, so the handle is found
#   by listing the top-level windows and keeping those of the launched process
#   ID. Of any other window only the owning process ID is asked for.
# - It validates the process identity before it touches a window: the process
#   is a child of the harness process and runs the expected executable. The
#   window must belong to that process ID and have the expected title. Every
#   element read is checked against the process ID.
# - Any mismatch or unexpected error aborts the whole read. While app_launch
#   polls, an element that disappears counts as "not readable yet".
# - Before and after the reading it asks whether the window being read is
#   the OS foreground window (GetForegroundWindow compared with that handle).
#   Only the yes or no is kept, and it is reported only if the window then
#   passes validation: the foreground window itself is not reported, nothing
#   is asked of it, and the foreground is never changed. The harness keeps
#   the two answers beside its keyboard-focus check.
# - With VFA_UIA_ICON_EXE set, it also reads the window's large and small
#   class icons (a Win32 read on the validated window handle,
#   GetClassLongPtrW) and compares the pixels of each with icon resource 1 of
#   that executable at the same size, mapped as a data file (LoadLibraryExW
#   without running its code). It also reports which of that executable's
#   images, scaled by Windows in memory, gives the small icon. With
#   VFA_UIA_ICON_FILE set, every image of the resource is compared with that
#   .ico file. Nothing is drawn on screen and no screen content is read. The
#   reader is tests/uia_icon_reader.cs.
#
# Windows PowerShell 5.1 runs it through -EncodedCommand. Input comes from
# environment variables; output is one line of ASCII JSON on stdout. app_launch
# (VFA_UIA_LAUNCH set) talks in lines instead: "warm" out, the process ID in,
# "readable" out, the reading out, "stopped" in, the windows left out.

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

function Read-Harness {
    $line = [Console]::In.ReadLine()
    if ($null -eq $line) { throw 'the harness closed its input' }
    $line
}

# PowerShell turns an error inside a .NET property getter into $null, which is
# what a property of a vanished element gives.
function Assert-Available($value) {
    if ($null -eq $value) {
        throw (New-Object System.Windows.Automation.ElementNotAvailableException)
    }
}

# Process identity, read for the target process ID only.
function Assert-Process {
    $process = Get-CimInstance -ClassName Win32_Process -Filter "ProcessId = $target"
    if ($null -eq $process) { throw 'the target process is not running' }
    if ([int]$process.ParentProcessId -ne $parent) {
        throw 'the target process is not a child of the harness'
    }
    if (-not [string]::Equals([string]$process.ExecutablePath, $executable,
            [StringComparison]::OrdinalIgnoreCase)) {
        throw 'the target process does not run the expected executable'
    }
}

# The validated window's class and every element of its tree.
function Read-Window([int64]$hwnd) {
    $window = [System.Windows.Automation.AutomationElement]::FromHandle([IntPtr]$hwnd)
    $current = $window.Current
    Assert-Available $current
    Assert-Available $current.ProcessId
    Assert-Available $current.Name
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
        Assert-Available $info
        Assert-Available $info.ProcessId
        Assert-Available $info.ControlType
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
    @{ class = $current.ClassName; nodes = $nodes }
}

# $null when the C# reader is not loaded (neither icon nor launch mode).
function Test-Foreground([int64]$hwnd) {
    if (-not ('VfaWindowFinder' -as [type])) { return $null }
    [bool][VfaWindowFinder]::IsForeground($hwnd)
}

function Read-Icon([int64]$hwnd) {
    if (-not (Test-Path -LiteralPath $iconSource -PathType Leaf)) {
        throw 'the application executable is missing'
    }
    $reading = [VfaIconReader]::Read([IntPtr]$hwnd, $iconSource)
    [ordered]@{
        class_icon               = $reading.ClassIcon
        small_class_icon         = $reading.SmallClassIcon
        width                    = $reading.Width
        height                   = $reading.Height
        matches_application_icon = $reading.MatchesApplicationIcon
        small_width              = $reading.SmallWidth
        small_height             = $reading.SmallHeight
        small_different_pixels   = $reading.SmallDifferentPixels
        small_matches_application_icon = $reading.SmallMatchesApplicationIcon
        small_scaled_from_size   = $reading.SmallScaledFromSize
        small_source_sizes       = $reading.SmallSourceSizes
        small_source_different_pixels = $reading.SmallSourceDifferentPixels
    }
}

# Whether the nodes hold every control the harness waits for.
function Test-Expected($nodes) {
    foreach ($line in ([string]$env:VFA_UIA_EXPECT).Split("`n")) {
        $kind, $name = $line.Split("`t")
        $held = @($nodes | Where-Object {
            $_.type -ceq "ControlType.$kind" -and $_.name -ceq $name
        })
        if ($held.Count -eq 0) { return $false }
    }
    $true
}

try {
    $launch = [bool]$env:VFA_UIA_LAUNCH
    $parent = [int]$env:VFA_UIA_PARENT
    $title = [string]$env:VFA_UIA_TITLE
    $executable = [string]$env:VFA_UIA_EXE
    $iconSource = [string]$env:VFA_UIA_ICON_EXE
    $iconFile = [string]$env:VFA_UIA_ICON_FILE
    Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
    if ($iconSource -or $launch) {
        # The C# reader (uia_icon_reader.cs) comes in an environment
        # variable: the encoded command line has no room for it.
        $iconReader = [string]$env:VFA_UIA_ICON_READER
        if (-not $iconReader) { throw 'the icon reader source is missing' }
        Add-Type -TypeDefinition $iconReader
    }
    if ($launch) {
        # Loaded before the application starts, so that this start-up time is
        # not part of the harness's time sample.
        Write-Result @{ stage = 'warm' }
        $target = [int](Read-Harness)
        $hwnd = [int64]0
    } else {
        $target = [int]$env:VFA_UIA_PID
        $hwnd = [int64]$env:VFA_UIA_HWND
    }
    if ($target -le 0 -or $parent -le 0 -or -not $title -or -not $executable -or
        ($hwnd -eq 0 -and -not $launch)) {
        throw 'incomplete probe input'
    }
    Assert-Process

    $polling = $null
    $foregroundBefore = $null
    if ($launch) {
        $clock = [System.Diagnostics.Stopwatch]::StartNew()
        $read = $null
        $polls = 0
        $vanished = 0
        $readable = $false
        while ($true) {
            $polls++
            $found = @([VfaWindowFinder]::Find($target, $false))
            if ($found.Count -gt 1) { throw 'the launched process shows more than one window' }
            if ($found.Count -eq 1) {
                $hwnd = $found[0]
                try {
                    $before = Test-Foreground $hwnd
                    $read = Read-Window $hwnd
                    # Kept with the tree it belongs to, not with a later poll.
                    $foregroundBefore = $before
                    $readable = Test-Expected $read.nodes
                } catch [System.Windows.Automation.ElementNotAvailableException] {
                    $vanished++
                }
            }
            if ($readable -or $clock.ElapsedMilliseconds -ge [int]$env:VFA_UIA_WAIT_MS) { break }
            Start-Sleep -Milliseconds ([int]$env:VFA_UIA_PAUSE_MS)
        }
        if ($null -eq $read) { throw 'no window of the launched process appeared' }
        if ($readable) { Write-Result @{ stage = 'readable' } }
        $polling = [ordered]@{ polls = $polls; vanished = $vanished; readable = $readable }
    } else {
        $foregroundBefore = Test-Foreground $hwnd
        $read = Read-Window $hwnd
    }
    $foregroundAfter = Test-Foreground $hwnd

    $icon = $null
    if ($iconSource) { $icon = Read-Icon $hwnd }
    $images = $null
    if ($iconFile) {
        $compared = [VfaIconReader]::CompareImages($iconSource, $iconFile)
        $images = [ordered]@{
            stored_sizes     = $compared.StoredSizes
            reference_sizes  = $compared.ReferenceSizes
            different_pixels = $compared.DifferentPixels
        }
    }

    Write-Result ([ordered]@{
        icon = $icon
        icon_images = $images
        polling = $polling
        identity = [ordered]@{
            process_id_matches      = $true
            parent_matches          = $true
            executable_matches      = $true
            window_handle_matches   = $true
            title_matches           = $true
            window_class            = $read.class
            every_element_same_pid  = $true
        }
        foreground = [ordered]@{
            before_read = $foregroundBefore
            after_read  = $foregroundAfter
        }
        nodes = $read.nodes
    })
    if ($launch) {
        if ((Read-Harness) -ne 'stopped') { throw 'unexpected harness input' }
        Write-Result @{ windows_left = @([VfaWindowFinder]::Find($target, $true)).Count }
    }
    exit 0
} catch {
    Write-Result ([ordered]@{ error = $_.Exception.Message })
    exit 1
}
