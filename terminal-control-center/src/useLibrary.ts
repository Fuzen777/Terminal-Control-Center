import { useCallback, useEffect, useState } from "react"
import { useQuery, useQueryClient } from "@tanstack/react-query"
import {
  addRoot,
  configErrors,
  listEntries,
  listRoots,
  listVirtualFolders,
  onConfigError,
  onIndexChanged,
  pickFolder,
  queryKeys,
} from "./api"
import { describeRootError, type ErrorDescription } from "./errors"
import { strings } from "./strings"

/** The roots, as Settings and the sidebar show them. */
export function useRoots() {
  return useQuery({ queryKey: queryKeys.roots, queryFn: listRoots })
}

/** Virtual folders resolved against the live index. Refreshed when the index changes or a folder mutates. */
export function useVirtualFolders() {
  return useQuery({ queryKey: queryKeys.virtualFolders, queryFn: listVirtualFolders })
}

/** Every entry and the roots being scanned, read again whenever the app says the index changed. */
export function useEntries() {
  const queryClient = useQueryClient()
  useEffect(() => {
    // A config's change, by hand or from the details, reaches the list, the command lines (a working folder or an
    // interpreter changes them), the ignore globs and the orphaned settings this way.
    const listening = onIndexChanged(() => {
      void queryClient.invalidateQueries({ queryKey: queryKeys.entries })
      void queryClient.invalidateQueries({ queryKey: queryKeys.entryDetails })
      void queryClient.invalidateQueries({ queryKey: queryKeys.virtualFolders })
      void queryClient.invalidateQueries({ queryKey: queryKeys.commandLine })
      void queryClient.invalidateQueries({ queryKey: queryKeys.ignoreGlobs })
      void queryClient.invalidateQueries({ queryKey: queryKeys.orphanedEntries })
    })
    return () => void listening.then((unlisten) => unlisten())
  }, [queryClient])
  return useQuery({ queryKey: queryKeys.entries, queryFn: listEntries })
}

/** Roots' configs that don't parse now, read again when the app says one started or stopped failing. */
export function useConfigErrors() {
  const queryClient = useQueryClient()
  useEffect(() => {
    const listening = onConfigError(() => void queryClient.invalidateQueries({ queryKey: queryKeys.configErrors }))
    return () => void listening.then((unlisten) => unlisten())
  }, [queryClient])
  return useQuery({ queryKey: queryKeys.configErrors, queryFn: configErrors })
}

/** Add Folder…: asks for a folder, then adds it as a root. Says why when it can't be added. */
export function useAddFolder() {
  const queryClient = useQueryClient()
  const [adding, setAdding] = useState(false)
  const [error, setError] = useState<ErrorDescription | null>(null)
  const addFolder = useCallback(async () => {
    const path = await pickFolder(strings.roots.pickFolder)
    if (path === null) return
    setAdding(true)
    setError(null)
    try {
      await addRoot(path)
      await queryClient.invalidateQueries({ queryKey: queryKeys.roots })
    } catch (failure) {
      setError(describeRootError(failure))
    } finally {
      setAdding(false)
    }
  }, [queryClient])
  return { addFolder, adding, error }
}
