#Requires AutoHotkey v2.0

TestHostedDesktopFixtures() {
    if EnvGet("GITHUB_ACTIONS") != "true" || EnvGet("RUNNER_ENVIRONMENT") != "github-hosted"
        return

    root := A_ScriptDir "\.."
    if FileExist(root "\config.ini") || FileExist(root "\snippets.local")
        throw Error("Hosted desktop fixtures need a clean checkout.")

    TestInstalledStartup(root)
    TestInstalledPicker(root)

    ; The runner clipboard starts with this fabricated value before any test reads it.
    sample := "Croft ledger fixture"
    AssertEqual(WriteClipboardText(sample) == sample, true, "Clipboard confirms the fixture write")
    AssertEqual(ReadClipboardText() == sample, true, "Clipboard adapter reads back the fixture text")

    ; The test process exits after this fixture and releases its Excel shortcut.
    TestExcelDesktopFailures(root)
}

TestInstalledStartup(root) {
    config := root "\config.ini"
    ; CREATE_NEW preserves any existing config.
    handle := DllCall("CreateFileW", "Str", config, "UInt", 0x40000000, "UInt", 0,
        "Ptr", 0, "UInt", 1, "UInt", 0x80, "Ptr", 0, "Ptr")
    if handle = -1
        throw OSError()
    try {
        DllCall("CloseHandle", "Ptr", handle)
        FileAppend("[Scope]`nApplications=EXCEL.EXE,`n", config, "UTF-8-RAW")
        seen := {Text: ""}
        command := '"' A_AhkPath '" /ErrorStdOut "' root '\accounting-hotkeys.ahk"'
        AssertEqual(RunStartupFixture(command, DismissStartupError.Bind(seen)), 1, "Invalid settings exit with status 1")
        AssertEqual(InStr(seen.Text, "Applications must not contain empty entries.") > 0, true, "Startup explains the invalid scope")
    } finally FileDelete(config)
}

DismissStartupError(seen, pid) {
    if dialog := WinExist("AU accounting hotkeys ahk_class #32770 ahk_pid " pid) {
        seen.Text := WinGetText("ahk_id " dialog)
        WinClose("ahk_id " dialog)
    }
}

TestInstalledPicker(root) {
    settings := ReadSettings(root "\config.example.ini")
    selector := "AU accounting commands ahk_pid " ProcessExist()
    try {
        ShowPicker(settings)
        first := WinWaitActive(selector, , 3)
        if !first
            throw Error("The installed picker did not open.")
        ShowPicker(settings)
        AssertEqual(WinWaitActive(selector, , 3) != 0, true, "The installed picker reopens")
        AssertEqual(WinExist("ahk_id " first), 0, "Reopening closes the first picker")
        AssertEqual(WinGetList(selector).Length, 1, "Only one picker is displayed")

        seen := ObservePickerDialog((*) => (ShowPicker({}), true), "Could not open accounting commands", (dialog) => WinClose("ahk_id " dialog))
        AssertEqual(seen.Dialog != 0, true, "Invalid picker settings display a diagnostic")
        AssertEqual(WinExist(selector), 0, "Failed reopening leaves no stale picker")
    } finally {
        for window in WinGetList(selector) {
            WinClose("ahk_id " window)
            WinWaitClose("ahk_id " window, , 3)
        }
    }
}

TestExcelDesktopFailures(root) {
    fixtureWindow := Gui(, "AU hotkeys: fabricated non-Excel window")
    fixtureWindow.AddEdit("w200")
    tooltips := "ahk_class tooltips_class32 ahk_pid " ProcessExist()
    attempted := []
    UnreachablePrecedent(app, target) {
        attempted.Push(target)
        throw Error("The fabricated cell is unavailable.")
    }
    try {
        fixtureWindow.Show()
        if !WinWaitActive("ahk_id " fixtureWindow.Hwnd, , 3)
            throw Error("The non-Excel fixture could not receive focus.")
        settings := ReadSettings(root "\config.example.ini")
        settings.Applications := []
        settings.Keys := Map("ExcelAccounting", "^!F12")
        RegisterHotkeys(settings)
        ; The global fallback receives the key when the Excel variant is inactive.
        received := false
        Hotkey("^!F12", (*) => received := true)
        try {
            SendLevel(1)
            SendEvent("^!{F12}")
            deadline := A_TickCount + 2000
            while !received && A_TickCount < deadline
                Sleep(10)
            AssertEqual(received, true, "The non-Excel window receives the fallback shortcut")
        } finally {
            SendLevel(0)
            Hotkey("^!F12", "Off")
        }

        called := false
        RunExcelCommand((_) => called := true)
        AssertEqual(called, false, "A missing worksheet never runs the formatting command")
        AssertEqual(WinWait(tooltips, , 2) != 0, true, "A missing worksheet displays a tooltip")
        ToolTip()

        target := {Application: {Goto: UnreachablePrecedent}}
        PrecedentPanel.Go(target)
        AssertEqual(attempted.Length, 1, "Navigation tries the unavailable cell once")
        AssertEqual(WinWait(tooltips, , 2) != 0, true, "An unavailable cell displays a tooltip")
    } finally {
        ToolTip()
        fixtureWindow.Destroy()
    }
}
