; Copyright 2026 Ryan Duguid
; SPDX-License-Identifier: Apache-2.0
;
; Bundled fiscal-period hotstrings for Australian BAS quarters and financial
; years. The picker loads each :T: entry out of the box without running this
; file; run it with AutoHotkey v2 to type the triggers directly. If you copy it
; into snippets.local to customise wording, use unique trigger names across
; both folders.
#Requires AutoHotkey v2.0

:T:zzbas1::BAS Q1 (1 July to 30 September): standard quarterly BAS due 28 October (next business day if a weekend or public holiday).
:T:zzbas2::BAS Q2 (1 October to 31 December): standard quarterly BAS due 28 February (next business day if a weekend or public holiday, no later online or agent date).
:T:zzbas3::BAS Q3 (1 January to 31 March): standard quarterly BAS due 28 April (next business day if a weekend or public holiday).
:T:zzbas4::BAS Q4 (1 April to 30 June): standard quarterly BAS due 28 July (next business day if a weekend or public holiday).
:T:zzfy::Australian financial year (FY): 1 July to 30 June (Q1 Jul-Sep, Q2 Oct-Dec, Q3 Jan-Mar, Q4 Apr-Jun).
