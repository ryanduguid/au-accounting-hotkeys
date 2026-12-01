// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

#pragma once

#include <cstdio>
#include <cstdlib>
#include <map>
#include <string>

namespace CoverageProbe
{
	struct Trace
	{
		wchar_t directory[MAX_PATH] {};
		std::map<FileIndexType, std::map<LineNumberType, bool>> files;

		Trace()
		{
			auto length = GetEnvironmentVariableW(L"AHK_COVERAGE_DIR", directory, _countof(directory));
			if (length >= _countof(directory))
			{
				fputs("AutoHotkey coverage directory is too long.\n", stderr);
				exit(EXIT_FAILURE);
			}
		}
	};

	inline Trace &State()
	{
		static Trace trace;
		return trace;
	}

	inline bool Executable(ActionTypeType action, int args)
	{
		// Block delimiters and handler labels have no statement of their own.
		switch (action)
		{
		case ACT_INVALID:
		case ACT_BLOCK_BEGIN:
		case ACT_BLOCK_END:
		case ACT_EXIT:
		case ACT_ELSE:
		case ACT_CATCH:
		case ACT_FINALLY:
			return false;
		case ACT_CASE:
			return args != 0;
		default:
			return true;
		}
	}

	inline void Register(const Line &line)
	{
		auto &trace = State();
		if (trace.directory[0] && line.mLineNumber && Executable(line.mActionType, line.mArgc))
			trace.files[line.mFileIndex].emplace(line.mLineNumber, false);
	}

	inline void Hit(const Line &line)
	{
		auto &trace = State();
		if (!trace.directory[0] || !Executable(line.mActionType, line.mArgc))
			return;
		auto file = trace.files.find(line.mFileIndex);
		if (file == trace.files.end())
			return;
		auto point = file->second.find(line.mLineNumber);
		if (point != file->second.end())
			point->second = true;
	}

	inline bool Write()
	{
		auto &trace = State();
		if (trace.files.empty())
			return true;
		std::wstring file(trace.directory);
		// The tests can start additional interpreter processes.
		file += L"\\" + std::to_wstring(GetCurrentProcessId()) + L".lcov";
		FILE *output;
		if (_wfopen_s(&output, file.c_str(), L"wx, ccs=UTF-8"))
			return false;
		bool written = true;
		for (const auto &fileLines : trace.files)
		{
			auto fileIndex = fileLines.first;
			if (fileIndex >= Line::sSourceFileCount || !Line::sSourceFile[fileIndex])
			{
				written = false;
				break;
			}
			written = fwprintf(output, L"SF:%ls\n", Line::sSourceFile[fileIndex]) >= 0 && written;
			for (const auto &line : fileLines.second)
				written = fwprintf(output, L"DA:%u,%d\n", line.first, int(line.second)) >= 0 && written;
			written = fwprintf(output, L"end_of_record\n") >= 0 && written;
		}
		return fclose(output) == 0 && written;
	}
}
