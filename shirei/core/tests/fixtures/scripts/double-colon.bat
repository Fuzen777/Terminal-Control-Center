@echo off
:: Deletes the empty folders under this one.
::
:: Asks first.
for /d /r %%f in (*) do rd "%%f" 2>nul
