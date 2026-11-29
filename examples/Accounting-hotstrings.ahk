; Copyright 2026 Ryan Duguid
; SPDX-License-Identifier: Apache-2.0
;
; Example hotstrings for an accountant or bookkeeper. Copy this file into
; snippets.local to have the picker list each entry, or run it with AutoHotkey v2
; to type the text as you work. The picker only reads it and never runs it.
;
; Each abbreviation starts with zz and waits for an ending character (space,
; Enter or punctuation) before it fires, so ordinary words never trigger it.
; Fill the [square brackets] after the text is typed.
#Requires AutoHotkey v2.0

:T:zzgstq::Please confirm whether this amount includes GST, is GST-free or has no GST: [amount].
:T:zzbasq::Please send the BAS source reports for [period], with the GST reconciliation if you have one.
:T:zzabnq::Please confirm the supplier's ABN and that it is current on the ABN Lookup: [supplier].
:T:zzfbtq::Please confirm whether this benefit was provided to an employee or associate, with its date and cost: [item].
:T:zzsuper::Superannuation guarantee for [quarter] is due 28 days after quarter end, so the payment must reach the fund by then.
:T:zzrecon::Bank reconciliation for [account] agrees to the statement balance at [date]: difference nil.
