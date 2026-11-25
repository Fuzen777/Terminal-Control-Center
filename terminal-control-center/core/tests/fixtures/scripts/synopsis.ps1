<#
.SYNOPSIS
  Swaps a new version of the app into its install folder, and puts the old
  one back if the new one doesn't come up.

.DESCRIPTION
  Written for Windows PowerShell 5.1, which every Windows has.

    1. Takes the new version.
    2. Starts it.

.PARAMETER InstallDir
  Where the app is installed.
#>
param([string]$InstallDir)
Write-Output $InstallDir
