@echo off
setlocal EnableDelayedExpansion
title Check
rem Checks the Rust code's formatting, runs Clippy with warnings as errors and the Rust tests, then type-checks, lints and
rem tests the UI. Stops at the first failure.
cd /d "%~dp0.." || exit /b 1
rem Not part of the header.
